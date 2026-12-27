# Local notifications on five platforms (design)

**Status:** written on 2026-12-26. Nothing here is built. The plan is [`../plans/2026-12-26-notifications-everywhere.md`](../plans/2026-12-26-notifications-everywhere.md); its eight questions wait for the maintainer, and this design is written as if each is answered as recommended. It extends [`../plans/2026-12-15-essentials-notifications.md`](../plans/2026-12-15-essentials-notifications.md) ("the Android plan") to the iPhone, the Mac, Linux and Windows for 0.1.0 ([D-OSS-21](../decisions.md#d-oss-21), [D-PLUGIN-19](../decisions.md#d-plugin-19)).

**How facts are marked.** A claim about a system has a link, or names a file read here: an SDK header, or a source at a named version. *Unverified* means no source was read, or none says it. "The halves' spec" is [`2026-12-23-plugin-halves-apple-desktop.md`](2026-12-23-plugin-halves-apple-desktop.md).

**What it builds:** the plugin `framebind-plugin-notifications`, channel `framebind.notifications` (secret, 1,024 bytes): an app posts, replaces, removes and schedules notifications, and learns which one was tapped. No push, no app code while the app is closed, no buttons, pictures, replies, badges or sounds of the app's own.

## 1. One API over five systems

### 1.1 What the app writes

The names are settled in task NT-4.

```rust
const SYNC_DONE: NotificationId = NotificationId::new(0);   // 0 to 23; another number does not compile
const INBOX: Place = Place::new(1);                         // a number the app gives a meaning

show(SYNC_DONE, Notification::fixed("Sync finished").place(INBOX), |result| { .. });
schedule(REMINDER, after_ms, Notification::fixed("Time for your backup"), |result| { .. });
remove(SYNC_DONE, |result| { .. });
clear(|result| { .. });          // at lock and at sign-out
on_tap(|tap| { .. });            // tap.id and tap.place
access(|state| { .. }); request_access(|state| { .. }); open_settings(|opened| { .. });
abilities(|abilities| { .. });   // what this system can do
```

| Part | Rule |
| --- | --- |
| **Id** | A number from 0 to 23, the same in every run. It is the tag: a `show` of an id replaces what that id has on screen and what it has scheduled. A fixed, small set means that `clear` knows every name an earlier run can have left, on systems that give no list (Linux), and that nothing about the notifications is stored |
| **Text** | A title (1 to 96 bytes, with a character that shows something, as a public title too) and an optional text (up to 192 bytes), checked by the Live Updates plugin's character rules. Section 2.3 says how the API keeps user text out by default |
| **Place** | An optional `u32`. It goes to the system with the notification and comes back with the tap. Never a text, a link or a record's id |
| **Channel** | Up to 8, each with an id of the app's code, a name in the user's language and an importance: `Silent`, `Normal`, `Urgent`. One default channel exists |
| **Buttons** | None in 0.1.0. A button brings a second hostile input and, on Apple, a set of categories that one owner has to write for the whole app |

The Android plan let an app choose any `i32` and kept a separate set of 16 slots for scheduled ones. One set of 24 ids replaces both.

### 1.2 What each system does with it

| | Android | iPhone, Catalyst, Mac | Linux | Windows |
| --- | --- | --- | --- | --- |
| Posted through | `Notification.Builder`, in Kotlin | UserNotifications, in Rust | the portal's `Notification`, in Rust | a toast (`ToastNotifier`), in Rust |
| Replace by id | tag and id | the request's identifier. A new request with it "will alert for the new notification request and replace the existing delivered notification" (`UNUserNotificationCenter.h:62`) | the portal's `id`: "If the application reuses the same ID without withdrawing, the notification is updated" ([portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Notification.html)). KDE's portal posts a second one, so there the old one is removed first | `Tag` in a `Group` ([page](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.tag)) |
| Channel | a `NotificationChannel`, with a page of its own in the settings | the thread identifier, which "groups related notifications" ([page](https://developer.apple.com/documentation/usernotifications/unnotificationcontent/threadidentifier)); no settings page | no such thing: only the importance is used | the same |
| `Silent` | `IMPORTANCE_LOW` | passive: "does not light up screen or play sound" (`UNNotificationContent.h:21`) | `low` | `SuppressPopup`: "places the toast notification silently into the action center" ([page](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.suppresspopup)) |
| `Urgent` | `IMPORTANCE_HIGH` | as `Normal`: the time-sensitive level needs an entitlement (`UNUserNotificationCenter.h:31`) | `high` | as `Normal` |
| Ask for permission | the system's dialog, API 33 and later | the system's dialog, once: "Subsequent authorization requests don't prompt the person" ([page](https://developer.apple.com/documentation/usernotifications/asking-permission-to-use-notifications)) | none exists: `Granted` | none exists: `Granted`, or `Blocked` when `ToastNotifier.Setting` says that the user or a policy turned them off ([page](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotifier.setting)) |
| `open_settings` | the app's notification page | iPhone: the app's notification page (`UIApplicationOpenNotificationSettingsURLString`, `UIApplication.h:621`). Mac: no public address found, answers "no page" | "no page" | `ms-settings:notifications` ([list](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings)) |
| A post that does not show is reported | yes | yes: not allowed | **no.** GNOME Shell refuses a program with no `.desktop` file, and the portal has answered the app by then (section 4) | yes, from `Setting` |
| How long it stays | until removed; 3 days at most where the system's flag for it is on (`NotificationManagerService.java:636`, `:8800`, [android-16](https://android.googlesource.com/platform/frameworks/base/+/refs/tags/android-16.0.0_r1/services/core/java/com/android/server/notification/NotificationManagerService.java)) | until removed (no limit found) | GNOME: also over a new login. Elsewhere the server's own time | 3 days: "the default and maximum" ([page](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/manage-app-notifications)) |

### 1.3 A tap

| | The app runs | The app was closed |
| --- | --- | --- |
| Android | The plugin's own activity, not exported, takes the id and the place, brings the app to the front and ends. Android forbids starting an activity from a receiver or a service after a tap, and asks for a `PendingIntent` to an activity ([page](https://developer.android.com/about/versions/12/behavior-changes-12)) | The same activity starts the process. It keeps the tap in memory, and the app gets it once its Rust side listens |
| iPhone, Catalyst, Mac | The delegate's `didReceiveNotificationResponse:` | The same method, if the delegate is set before the app has launched (section 3.2) |
| Linux | `ActivateAction` on the app's own bus name (section 4.2) | The bus starts the program and then delivers the same call. Needs an installed service file |
| Windows | `INotificationActivationCallback::Activate`, on a thread of COM's | Windows starts the program, then calls the same method (section 5.2) |

What reaches the app is always `Tap { id, place }`: two numbers, checked for their range, and nothing else. At most one tap waits for a listener; a newer one replaces it. A tap that carries no valid pair still opens the app and tells it nothing.

### 1.4 At a time

`schedule` takes the delay in milliseconds, 1 to 30 days, since Rust reads no clock. The text is fixed when it is scheduled.

| System | Shows while the app is closed | What it does |
| --- | --- | --- |
| Android | yes | `setAndAllowWhileIdle`: at or after the time, by about a minute, or 15 in idle (`AlarmManager.java:1206-1212`, android-36). A restart clears it (`:56-63`). From Android 15 a force-stop cancels it ([page](https://developer.android.com/about/versions/15/behavior-changes-all)) |
| iPhone, Catalyst, Mac | yes: "If the delivery of the notification occurs when your app isn't running or in the background, the system interacts with the user for you" ([page](https://developer.apple.com/documentation/usernotifications/scheduling-a-notification-locally-from-your-app)) | `UNTimeIntervalNotificationTrigger`. The number of pending requests "is limited by the system" (`UNUserNotificationCenter.h:62`); the figure 64 is unverified, and 24 is under it. Whether one outlives a restart is unverified |
| Windows | **the sources disagree** | "regardless of whether your app is running at that time", inside a window of 5 minutes, else dropped ([guide](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/app-notifications-scheduled)). Microsoft's page for unpackaged apps limits the app's id to 129 characters because of scheduled toasts, so it takes for granted that they work there ([source, 2020 text](https://github.com/MicrosoftDocs/windows-dev-docs/blob/dfc8a9c1a08b4d4e8752133c913d1d6c59415871/hub/apps/design/shell/tiles-and-notifications/send-local-toast-other-apps.md)). The method's own page says it is "only supported in applications which use WinRT as their default application framework" ([page](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotifier.addtoschedule)). Task NT-0W tries it |
| Linux | no | The portal has no such call. `schedule` answers `NotificationError::NotOnThisSystem` at once. The plugin runs no timer of its own in its place: a reminder that comes only while the app is open would look like one that works |

The task's brief said that Windows has nothing that outlives the app. The first two pages say that it has. The design treats it as open until the probe.

### 1.5 What `remove` and `clear` take away

`clear` removes every notification of this plugin, shown and scheduled, from this run and from earlier ones, and nothing of the Live Updates plugin's or of the app's own.

| System | How | What the answer means |
| --- | --- | --- |
| Android | the 24 ids under the plugin's tag, and their alarms | gone |
| iPhone, Catalyst, Mac | pending and delivered requests by the 24 names, then a look at the system's list until none is there | gone |
| Linux | `RemoveNotification` for the 24 names, held until a post is 500 ms old, and once more a second later | asked: the portal tells nobody what became of it |
| Windows | `RemoveGroup` for the plugin's group ([page](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotificationhistory)), and `RemoveFromSchedule` | gone from the notification center, by the page's words |

A `clear` runs after every `show` sent before it. It is also a barrier in the app's half: until the platform half has taken it, no show and no schedule goes out, so what the app posts after a `clear` comes after it. One that a full queue refused never reached the half; the app gets `Busy` once, and the app's half sends it again after 1 s, then after waits that double up to a minute, until it is taken. One that reached the half and fails is made again after growing waits while the app runs, and the app is told of the failure. A notification is meant to outlive the app, so the plugin removes nothing when the app closes.

### 1.6 What a system cannot do is said by the API

`abilities` answers a struct that may grow:

| Field | Android | iPhone, Mac | Linux | Windows |
| --- | --- | --- | --- | --- |
| `hides_on_lock_screen` | true | false | false | false |
| `schedules_while_closed` | true | true | false | true: seen with the program ended on Windows Server (NT-0W) |
| `tells_place_of_tap` | true | true, unless the app has a delegate of its own | true when the bus can start the app, else false | true, unless Windows refused the app's class |
| `reports_when_off` | true | true | false | true |
| `asks_permission` | true from API 33 | true | false | false |

With no half registered every call answers `Unavailable`.

## 2. What leaves the app, and who can read it

### 2.1 Who reads it

| Reader | What is known |
| --- | --- |
| **A locked screen** | Android: nothing at `VISIBILITY_SECRET`. Apple: no setting for one notification; the user's "Show Previews" decides about the content (`UNNotificationSettings.h:29-38`). Linux: `hide-on-lock-screen` is a hint, and the server "is free to decide" when it has a policy of its own ([portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Notification.html)). Windows: the user's settings, "Show notifications on the lock screen" and, for one sender, "Hide content when notifications are on lock screen" ([page](https://support.microsoft.com/en-us/windows/notifications-and-do-not-disturb-in-windows-feeca47f-0baf-5680-16f0-8801db1a8466)); no property of a toast for it was found |
| **The system's history** | Android keeps one day when the user turned it on (`NotificationHistoryDatabase.java:56`, android-16). GNOME Shell writes every notification to a file under the user's home, unencrypted, until it is removed (`_saveNotifications`, [source](https://github.com/GNOME/gnome-shell/blob/main/js/ui/notificationDaemon.js)). Windows keeps toasts for up to 3 days in the notification center; the file they are in is known from people who examined it, not from Microsoft (unverified). Nothing of Apple's on this was read |
| **Other programs** | Android: every app with notification access; from Android 15 codes are taken out for untrusted ones ([page](https://developer.android.com/about/versions/15/behavior-changes-all)). Windows: an app with the listener capability and the user's yes ([page](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/notification-listener)). Linux: any program of the session can become a bus monitor, unless the desktop forbids it (unverified for each distribution). KDE's portal writes the whole notification, title and text, to its debug log ([source, 6.4](https://invent.kde.org/plasma/xdg-desktop-portal-kde/-/blob/v6.4.0/src/notification.cpp)); whether that log is on by default was not checked |
| **A watch** | Android: a phone's notifications are bridged by default ([page](https://developer.android.com/training/wearables/notifications/bridger)); the plugin sets `setLocalOnly(true)`. Apple: a notification goes to the watch when the phone is locked and the watch is worn and unlocked ([page](https://developer.apple.com/documentation/watchos-apps/taking-advantage-of-notification-forwarding)); no way to stop it for one notification was found |
| **A car** | iPhone: only with the CarPlay option (`UNUserNotificationCenter.h:26`), which the plugin does not ask for. Android Auto shows messaging notifications; the plugin posts none (unverified) |
| **Another computer** | iPhone to Mac: with iPhone Mirroring set up, the Mac "automatically receives Live Activities and notifications from your iPhone" ([page](https://support.apple.com/en-us/120421)). Windows: `NotificationMirroring` can forbid it ([page](https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.notificationmirroring)); the plugin does. Android to Windows through Phone Link: as an app with notification access |

### 2.2 The lock screen by default

The maintainer's rule for Live Updates ("Show it, document it", the halves' spec, 7.4) holds here, with Windows on the other side: a live update there raises no balloon, while a notification is a toast.

| `LockScreen` | Android | iPhone, Mac, Linux, Windows |
| --- | --- | --- |
| `Hidden`, the default | nothing on a secure lock screen | **posted with its title and nothing more**, on the unlocked screen too. Linux also gets the hint |
| `ShownUnlessUserHidesContent` | everything, unless the user hides sensitive content; then the fixed public title | the title and the text; the user's own setting decides on a locked screen. Linux gets `hide-content-on-lock-screen` |
| `Shown` | everything | the title and the text |

The rule is in one place, the plugin's shared engine: a half that cannot hide gets the title only, so it cannot post what it did not get.

### 2.3 No secret in a notification: the easy way

A vault needs one kind of notification: a fixed sentence that says something happened, and a tap that opens the app at the right screen, behind the app's own lock. The API makes that the shortest thing to write.

1. **`Notification::fixed` takes `&'static str`.** The app's own words, in any of its languages, fit. A `String` and a borrow of one do not compile. A text of the user's that is kept in a `static` (`OnceLock`, `LazyLock`) or leaked does compile, here and in `.text()`, as a public title and as a channel's name; the compiler cannot tell it apart, so the docs say never to pass one.
2. **Text from the user has another, longer name,** `Notification::with_user_text(title, text)`. Its doc starts with who reads it (2.1). A search for that name finds every place in an app where user text can leave it.
3. **A place is a number,** and its doc says to use one for a screen and never one for a record. The app finds the record itself, after its lock.
4. **`clear` at lock and at sign-out** is in the crate's first example.

What this does not stop: a user's text in a `static`, as above, and a fixed sentence can tell something by its time alone. The guide says both.

### 2.4 Threat model

| Threat | What stops it, or what is left |
| --- | --- |
| Someone who holds the locked phone reads a title | Android hides it. Elsewhere a fixed title is all there is |
| An app reads notifications | It reads what 2.3 let out. No mode hides text from it |
| Text stays after sign-out | `clear`, retried. Left: a history of the system's own (2.1), a copy on a watch, what a bus monitor kept |
| Another program makes a false tap | Android: the tap activity is not exported, so no other app can start it, unless it is root. Apple: the system alone calls the delegate. **Linux and Windows: any program of the same user can.** It can choose an id and a place, and start the app. The pair is checked for its range, and the docs say that a tap is a wish to go somewhere, never a proof that the user did something. An app that is locked stays locked |
| Another program takes the app's place | Linux: it can own the app's bus name first and get the taps, two numbers each. Windows: it can change the registry entries of its own user, and so what a tap starts. Both run with the user's rights already, and could change the app's own files |
| A notification that looks like another app's | The name and icon come from what is installed or registered, not from the text. The character rules refuse what turns or hides a text |
| Markup in a title | The portal's `body` is plain, but the GTK and KDE portals pass it to servers that read markup. The Live Updates half's `plain` handles it and is shared (section 6). On Windows texts go in as DOM text nodes, never pasted into XML |
| The app floods the user | One show at a time, 1,250 ms apart |

**Wipes.** The channel is secret on both sides. A waiting text is wiped when it is sent, replaced or dropped; a half's copy after the post. Not wiped: Kotlin and Foundation strings, the D-Bus message, WinRT's strings and XML document. **Logs:** nothing on any side; `Debug` prints lengths.

## 3. Apple

### 3.1 One delegate, one owner

The center has one `delegate`, weak (`UNUserNotificationCenter.h:42`). It decides about a notification that arrives while the app is in front, and it gets the taps. Today the Live Updates half sets one when the app has none.

**A new small crate, `framebind-notice-center`, owns it.** It is for Apple what `framebind-portal` is for Linux: what two halves need, once. It holds the UserNotifications declarations, the delegate class, and a list of owners by the prefix of their identifiers.

- **Who answers.** `dev.framebind.live_update.` belongs to Live Updates, `dev.framebind.notifications.` to this plugin. Each half gives the crate one owner with two functions: what to present, and what to do with a tap. An identifier with no owner gets no options and no tap, as with no delegate.
- **Order.** Registration order does not matter: the prefixes do not meet, and the delegate reads the list at each call. The first owner to register sets the delegate. At most 4 owners; a fifth is refused.
- **An app with its own delegate.** The crate never replaces one. Then the app's decides about every notification, taps do not reach the plugin, and `abilities().tells_place_of_tap` is false. A delegate that the app sets later replaces ours, with the same result. The guide names both prefixes. A function that lets an app's delegate pass calls on to ours can follow 0.1.0.
- **Rejected:** the notifications plugin as owner (a plugin crate does not depend on another, guideline 22, and an app may use Live Updates alone); the Swift shell as owner (it would link UserNotifications into every app); two delegates that call each other (the order would matter).

### 3.2 A tap that starts the app

"You must assign your delegate object [...] before your app finishes launching" ([page](https://developer.apple.com/documentation/usernotifications/unusernotificationcenterdelegate)).

- **Mac:** `HostApp.applicationDidFinishLaunching` makes the session, which runs the app's config, which makes the halves (`HostApp.swift`, `HostSession.swift`). The half's `new` claims its prefix, so the delegate is there before the method returns. Nothing in the shell changes.
- **iPhone and Catalyst:** the session is made in `scene(_:willConnectTo:)`, after launch (`HostSceneDelegate.swift`). So `application(_:didFinishLaunchingWithOptions:)` gets one line, `HostSession.prepare()`, over a new C function that makes the app's config there and keeps it for the first host. UIKit also gives a scene the response that started it ([page](https://developer.apple.com/documentation/uikit/uiscene/connectionoptions/notificationresponse)); whether the delegate is called as well is unverified. Task NT-10 tries it on Test Lab, and takes the scene's response if the delegate stays silent. A tap that comes both ways is told once.
- An app that lacks the line opens at a tap and learns no place. The template and the gallery have it.

### 3.3 In front, permission, Mac and iPhone

- **While the app is in front:** `Normal` and `Urgent` show a banner and go to the list, `Silent` to the list only. Without an answer from the delegate the system shows nothing (`UNUserNotificationCenter.h:96`).
- **Provisional access:** not asked for in 0.1.0. Such notifications "don't interrupt the person with a sound or banner, or appear on the lock screen" ([page](https://developer.apple.com/documentation/usernotifications/asking-permission-to-use-notifications)), which suits a vault, but an app that wants a real alert then has to ask again. An app that has the status reads `Granted`. A quiet way to ask can be added later without a break.
- **The Mac against the iPhone:** the same calls. The Mac has no settings address; a notification on the Mac is not sent to a watch by any page read here.
- **An ad-hoc signed Mac app** posts and removes notifications: the Live Updates check app is signed so and does it on macOS 27.3 (`plugins/live-update/apple/tests/notices/run.sh`). Not known: whether macOS keeps the user's permission when an ad-hoc app is built again, since its signature changes. A program with no bundle identifier has no center and answers `Unavailable`.

## 4. Linux

### 4.1 The portal, not `org.freedesktop.Notifications`

| | Portal | `org.freedesktop.Notifications` |
| --- | --- | --- |
| Outlives the app | "notifications are expected to outlast the running application" ([portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Notification.html)) | GNOME Shell drops an app's notifications when its connection ends (`_onNameVanished`, [source](https://github.com/GNOME/gnome-shell/blob/main/js/ui/notificationDaemon.js)) |
| Remove after a restart | by the app's own name for it | by a number the server gave ([spec](https://specifications.freedesktop.org/notification/latest/protocol.html)), which the app would have to store |
| A tap on a closed app | yes, through D-Bus activation | a signal to nobody |
| Lock screen | a hint, version 2 | none in the page read |
| In a sandbox | yes | a permission of its own (unverified) |

So the portal, as Live Updates uses it. With no portal, or one that refuses the app, a show answers "notifications off". Version 1 refuses the lock-screen hint, and the post goes without it, as it does there.

**The app id** is told to the portal on every connection by `framebind-portal`. GNOME Shell refuses an app with no `<app id>.desktop` (`InvalidAppError`, same source). The gallery's build and `framebind build linux` write that file already.

### 4.2 The tap

A notification's `default-action` whose name starts with `app.` is called on the app itself, with `ActivateAction()` of `org.freedesktop.Application`; any other name comes as a signal (portal page). What the desktops do, from their sources:

| | `app.` action | Another action | No action |
| --- | --- | --- | --- |
| GNOME Shell | calls the app's bus name, which the bus starts if a service file names it (`shell_app_activate_action`, [source](https://github.com/GNOME/gnome-shell/blob/main/src/shell-app.c)) | a signal, and `Activate` on the app's name (seen on 48.7), which the bus starts too; it says nothing of the notification | starts the app from its `.desktop` file (seen on 48.7), or shows its window |
| GTK's portal | the same call ([source](https://github.com/flatpak/xdg-desktop-portal-gtk/blob/main/src/notification.c)) | `Activate` on the app's name, and a signal | nothing |
| KDE's portal, 6.4 | the same call ([source](https://invent.kde.org/plasma/xdg-desktop-portal-kde/-/blob/v6.4.0/src/notification.cpp)) | as GTK's | nothing |

The signal goes to the connection that posted, and the portal's service forgets it when that connection ends (`action_invoked`, [1.20.0](https://github.com/flatpak/xdg-desktop-portal/blob/1.20.0/src/notification.c)). So:

- **The action is `app.framebind-notice`, with the id and the place as its target.** The half owns the app's id as a bus name, on one connection and one thread (`framebind-notice-taps`), from the app's `on_tap` until it stops listening or closes. Both sleep at rest. An app with no `on_tap` has neither.
- **The service file.** `share/dbus-1/services/<app id>.service` beside the `.desktop` file: two lines, the name and the program. The bus reads such files from the data folders' `dbus-1/services` ([spec](https://dbus.freedesktop.org/doc/dbus-specification.html)). The program starts as from the menu; it needs no argument.
- **`DBusActivatable=true` stays out of the `.desktop` file.** With it the menu, too, would start the app over the bus and wait for `Activate`. The three programs above call the bus name without looking for that key. The [desktop entry spec](https://specifications.freedesktop.org/desktop-entry/latest/dbus.html) describes the interface together with the key. The bus and GNOME Shell do without it (tried, below); for KDE it rests on the source, and a person checks it there.
- **When the bus cannot start the app** (`ListActivatableNames` lacks its id) the post has no action. GNOME then opens the app and tells it nothing, and the other two do nothing. `tells_place_of_tap` is false.
- **Raising the window** needs the `activation-token` that comes with the call. The half puts it in `framebind-portal`, and the Linux host takes it on its next wake and gives it to the compositor (`xdg-activation-v1`). Without that step the place reaches the app and its window can stay behind others.

**As built** (2026-12-27):

- A post has the action only while the app listens and has its name. A tap on an app that runs without the name would start a second copy.
- A second copy waits in the bus's queue for the name. It says that it cannot tell places until the first copy is gone.
- With no service file, or a bus that refuses the name, the thread ends at once. The half looks for the file at each `on_tap`.
- Taps reach the app 250 ms apart at least. Of those between, the newest.
- A lost bus is looked for six times in a row, after 1 s and then after waits that double, and after that at the next post. A connection that had the name begins the count again. (Until `zbus` 6.9.0 one message with a flag that `zbus` did not know ended its reader, and any program could send it.)
- `dbus-daemon` kills a program that it started and that has no name after 120 s (`pending_activation_timed_out`, 1.16.2). It sets `DBUS_STARTER_BUS_TYPE` for it, so the half takes the name at its start then, holds it until the close and keeps the newest tap. `dbus-broker` (v37) starts a transient systemd unit, sets no variable and has no limit in its activation.
- A portal with no registry (before 1.19.4) gets no action: it takes a program's id from its systemd unit, and one that the bus started has none, so its `clear` would not reach what a run from the menu posted.
- The token of an `Activate` is not kept: no wake follows it.
- A call with a body over 8 KiB is refused before it is decoded: decoded values take many times the bytes.

The half answers `Activate` and `ActivateAction` for its one action. `Open` and every other action are refused. A target is `(uu)`, else refused; a token over 1,024 bytes or with a character outside printable ASCII is dropped.

**Tried on 2026-12-27** (Debian 13, in a container that is gone: `dbus-daemon` 1.16.6, GNOME Shell 48.7 with no screen, `xdg-desktop-portal` 1.20.3 with its GNOME part 48.0). The program was a small bus service with a service file and a `.desktop` file, neither with a `DBusActivatable` key. A separate process posted through the portal as the app and ended.

| What was done | What came |
| --- | --- |
| `gdbus call` of `ActivateAction` on the closed program's name | the bus started it, and the same call arrived 3 ms after its start, with its `(uu)` target and its token. A second call reached the running program |
| the same call on a name with no service file | `ServiceUnknown` |
| the notification with an `app.` action activated in GNOME Shell, program closed | the bus started it, and `ActivateAction` arrived with the target and an `activation-token` of 36 characters. The same twice |
| the same, program running | one `ActivateAction`, no second start |
| the same, no service file | nothing: the program did not start, and the notification was gone |
| an action with no `app.` | the bus started the program, which got `Activate` with a token and no word of the action |
| no action | the program started from its `.desktop` file, with no call |

- **The name arrives without its `app.`:** the post says `app.framebind-notice`, the call says `framebind-notice`. The half accepts that name alone.
- **A post with an action and no service file is worse than one with none:** a tap then does nothing at all. So the rule above, no action when the bus cannot start the app, matters on GNOME.
- **What this does not show:** the notification was activated from inside the shell (its own `activate()`), not with a click; the session ran as root with a stand-in for `logind`; and there was no window, so whether one comes to the front is not known. KDE was not tried.

**What stays:** the halves' spec (7.7) and the Live Updates README hold: a post that the notification server took over half a second to answer can outlive its removal on GTK and KDE.

**Plasma:** an expired notification goes to Plasma's history, out of the portal's reach, unless its priority is low (the halves' spec, 7.7). `clear` could then not remove it, so on Plasma every post is of low priority, and the channel's importance changes nothing there.

## 5. Windows

### 5.1 A toast needs an identity

Microsoft's sources give two ways for a program with no package:

1. **A Start menu shortcut** with an AppUserModelID: "Without a valid shortcut installed in the Start screen or in All Programs, you cannot raise a toast notification from a desktop app" ([page](https://learn.microsoft.com/en-us/windows/win32/shell/enable-desktop-toast-with-appusermodelid)).
2. **The registry alone:** `Software\Classes\AppUserModelId\<id>` with `DisplayName`, `IconUri` and `CustomActivator` ([the page for "other types of unpackaged apps"](https://github.com/MicrosoftDocs/windows-dev-docs/blob/dfc8a9c1a08b4d4e8752133c913d1d6c59415871/hub/apps/design/shell/tiles-and-notifications/send-local-toast-other-apps.md), as it was in 2025; its address now leads to a missing page). Microsoft's own toolkit does this in the user's own part of the registry, from the running app, with no shortcut ([source](https://github.com/CommunityToolkit/WindowsCommunityToolkit/blob/main/Microsoft.Toolkit.Uwp.Notifications/Toasts/Compat/ToastNotificationManagerCompat.cs)).

They contradict each other on the shortcut. The second is what a library of Microsoft's ships, so the design takes it, and task NT-0W proves it first.

**The app does it, not an installer.** The SDK makes no installer ([its plan](../plans/2026-12-20-framebind-sdk-desktop.md), C8). At the first call that needs it, never at the start, the half writes for the current user only:

| Key under `HKEY_CURRENT_USER\Software\Classes` | Value |
| --- | --- |
| `AppUserModelId\<app id>` | `DisplayName`: the window's title; `CustomActivator`: the class id |
| `CLSID\{class id}` | the app id, by which the half knows the class as the app's |
| `CLSID\{class id}\LocalServer32` | the program's path in quotes |

- **The class id** is random (`CoCreateGuid`), made once for each user and app and read back from the first key. No app shares one, and nobody has to write one down.
- The half writes again only when a value differs, as after the program moved. It checks what it reads.
- **To take it back:** `forget_registration()`, for an app's own uninstall step. The guide says that a program deleted by hand leaves the two keys behind: a name and a path, no user data.
- **The app id** is the one the app has (`desktop.id`). Windows allows 128 characters and no spaces ([page](https://learn.microsoft.com/en-us/windows/win32/shell/appids)); ours has no spaces, and one over 128 answers `Unavailable`. The Windows host sets it for the process before the first window (`SetCurrentProcessExplicitAppUserModelID`), and the half reads it from there. The taskbar then groups the app's windows by it, which changes a pin made before.

### 5.2 A tap after the app ended

"Notifications can be clicked at any point in time, even when your app isn't running. Thus, notification activation is handled through a COM activator" (the same page). COM starts the program with ` -Embedding` after its command line, and the program has 60 seconds to register its class ([page](https://learn.microsoft.com/en-us/windows/win32/com/localserver32)). The app starts as always and opens its window. The half registers the class as the app starts, once the host set the app id, where the app has its keys, else at the first post, and until the close: a vault that starts locked listens only after its unlock, and a running app that does not serve the class would get a second copy for a click. `Activate` gives the toast's `launch` text: `1;<id>;<place>`, at most 32 characters, read strictly. The half then restores the app's window and brings it to the front; Microsoft fixed the missing right to do so in build 16299, which is before our oldest (1809).

The other way, a made-up class id with taps through a web-like address, "will break activation of any other toast activations" ([page](https://github.com/MicrosoftDocs/windows-dev-docs/blob/dfc8a9c1a08b4d4e8752133c913d1d6c59415871/hub/apps/design/shell/tiles-and-notifications/toast-desktop-apps.md)), and any web page could open such an address. Rejected.

**Limit:** a program that runs as administrator "cannot send or receive app notifications" through the Windows App SDK ([page](https://learn.microsoft.com/en-us/windows/apps/develop/notifications/app-notifications/)). Whether the calls used here fail in the same way is unverified.

### 5.3 The balloon

0.1.0 takes toasts. A balloon (`Shell_NotifyIconW`) needs no registration, but on Windows 10 it stays "in the Notification Center until dismissed" and on Windows 11 it is gone with its banner ([page](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw)). So `clear` cannot keep its promise on one and nothing is kept on the other, and there is no tag, no schedule and no tap after the app ended. If NT-0W fails, the balloon is not the way out: Windows answers `Unavailable` in 0.1.0, and the maintainer is asked again.

Live Updates on Windows keeps its icon, taskbar bar and balloon. Moving it to toasts is not part of this.

## 6. Shared code, and two plugins in one app

### 6.1 What moves

Every move is a change of its own with no other edit (guideline 61). The moved code's tests go with it, with only their paths changed.

| What | From | To |
| --- | --- | --- |
| The text rules, `LockScreen`; the Kotlin parts | `plugins/live-update/rust`, its Kotlin module | `framebind-core`, `:host`: the Android plan's E13-0, unchanged. `LockScreen`'s lines about platforms stay in the plugins (rule 23) |
| The portal's calls with their answers and errors, `plain`, the app's name in a notification's name, the Plasma rule, the hold before a removal | `plugins/live-update/desktop/src/portal/`, `portal_notice/` | `framebind-portal`, a module `notification`; the state of a slot takes the number of slots as a parameter |
| The UserNotifications calls, the delegate, the look at the list until a notification is gone, which posts are over | `plugins/live-update/apple/src/notices/`, `notifier/`, `wait.rs` | `framebind-notice-center`; names, prefix and number of slots as parameters |
| The app window's lookup | `plugins/live-update/desktop/src/tray/owner.rs` | not moved: the file picker has its own too, and guideline 22 gives Windows halves no shared crate. The notifications half makes a third. Named here as a cost; one crate for the three is a question of its own |

### 6.2 What does not move

**The promise that an end leaves nothing on screen** is made by the Live Updates engine: calls in their order, held answers, the removal owed until made, the close that waits 250 ms (`plugins/live-update/rust/src/platform/`). None of that is touched, and its tests are not edited. The shared crates hold facts about a system: how long a removal is held, when a notification is certainly gone.

The notifications plugin has an engine of its own, much smaller. A notification outlives the app, has no stale time, and no removal at the close. Its retry of a failed `clear` is about 60 lines that look like Live Updates' and work on another state; they are not merged.

### 6.3 Both in one app

| | Live Updates | Notifications |
| --- | --- | --- |
| Android tag, channel | its own, as built | `framebind.notifications`, channels `framebind.notifications.<id>` |
| Apple identifier | `dev.framebind.live_update.<0..3>` | `dev.framebind.notifications.<0..23>` |
| Portal id | `framebind-live-update-<app>-<0..3>` | `framebind-notice-<app>-<0..23>` |
| Windows | the notification area's icon | toasts in the group `framebind.notifications` |
| At lock and sign-out | `end_all()` | `clear()` |

Neither call reaches the other's. An app that uses both calls both; the guide shows the two lines together. Both ask for the same permission, and either answer holds for both.

Together they post at most 4.8 times a second on Android, under the system's 5 (`DEFAULT_MAX_NOTIFICATION_ENQUEUE_RATE`, `NotificationManagerService.java:441`, android-16), and hold at most 28 of the 50 it keeps for a package (`:440`).

## 7. Limits

| Constant | Value | At the bound |
| --- | --- | --- |
| `MAX_NOTIFICATIONS` | 24 ids | another id does not compile, or `None` from a run-time number |
| `MAX_TITLE_BYTES`, `MAX_TEXT_BYTES` | 96, 192 | refused before it is sent |
| `MAX_CHANNELS`, `MAX_CHANNEL_ID_BYTES` | 8, 32 | refused |
| `MIN_SHOW_INTERVAL_MS`, `MAX_WAITING_SHOWS` | 1,250 ms, 8 | a newer show of a waiting id replaces it; a ninth answers `Busy` |
| `MAX_SCHEDULE_AHEAD_MS` | 30 days | refused; 0 too |
| `MAX_WAITING_TAPS` | 1 | the newer one stays |
| `MAX_NOTICE_OWNERS` | 4 | refused |
| `MAX_ACTIVATION_TOKEN_BYTES` | 1,024 | the token is dropped, the tap is not |
| `MAX_LAUNCH_CHARS` | 32 | the tap opens the app and tells nothing |
| a wait for the system | 2,000 ms, as Live Updates | the call fails; a post that lands after a `clear` is removed |

**Threads:** `framebind-notice-clear` (the app's half, everywhere: the wait before a refused `clear` is sent again; none at rest); `framebind-notice-pace` (the interval, the second removal, a retry; ends when idle) on every Rust half; `framebind-notice-work` (one for each call of the system, given up on after 5,000 ms) on the same halves; `framebind-notice-taps` on Linux. On Windows COM's own threads call the activator. A hook only signals, as in the halves' spec, 3.4.

**The wire's version.** Show, schedule, the reply of `abilities` and the tap start with one byte, 1. A change of one of these layouts takes the next number, and a reader refuses a number it does not know. The halves are published apart, so an app can hold two versions.

**Hostile input,** each with a test that it is refused: a reply or tap event of another length or range; extras of the Android receiver; a D-Bus target of another type, a sender that is flooding (only the newest tap is kept); a `launch` text that is too long, signed, padded or not a number; registry values of another type; `userInfo` that is no number.

## 8. Rule 17

A platform service: a test against a direct native call ([D-SCOPE-28](../decisions.md#d-scope-28), 3). Android: the Compose twin's page. Apple: a card on the SwiftUI twin's Platform page. Linux: the portal call that a plain `zbus` call makes from the same content, compared key by key at the tests' own portal. Windows: a direct WinRT post beside the half's, compared in the notification history. How long a post takes and how late a scheduled one comes ship as "built, not measured".

## 9. Not verified

- Windows, after the half's tests on Server 2022, Server 2025 and a Windows 11 on Arm (2026-12-27; toasts, schedules, removals and calls of the class work there): that a banner of the half shows, and how; the locked screen; a real click, and the window in front for it; that the registry entries are needed; a Windows 10 and an x64 Windows 11.
- That KDE starts the app from the service file with no `DBusActivatable` key. GNOME Shell 48.7 does (4.2). That the app's window comes to the front, on either.
- Which way a tap that starts an iPhone app reaches it.
- Whether a permission outlives a new build of an ad-hoc signed Mac app.
- Apple's figure of 64 pending requests, and pending requests after a restart.
- What each phone maker does to an inexact alarm. The Android plan's phone session looks at the maintainer's phone.
- How each system treats two running copies of one app. The names are the same, so one's `clear` takes the other's away.
