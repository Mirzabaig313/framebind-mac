# Autofill into Framebind's own text fields: design

Date: 2026-12-25. Status: approved by the maintainer on 2026-12-25 with every recommendation of section 15. Roadmap item R-APP-5. Not R-OFF-23, where an app fills other apps.

Nothing here was built or run. "Read" means read in a document or in source code today. "To check" means nobody has seen it work yet. Numbers in brackets point to the sources in section 14.

## 1. In short

| Platform | 0.1.0 | Can it be done safely? |
| --- | --- | --- |
| Android | A password manager fills every hinted field of the form | Yes. The platform has a public way for apps that draw their own UI |
| iPhone | The system can offer passwords and codes for the focused hinted field | Probably. Apple documents it for custom text views, but we have no iPhone to check it on, so it ships as "built, not checked on a device" |
| Mac | No automatic offer. The user picks from Edit > AutoFill, which types into the field | Apple documents automatic offers only for its own field classes. One short trial tells us more |
| Windows, Linux | No system autofill to join. A password manager types the text, and that must work | Typing: yes. A value other programs can set: not in 0.1.0 |

Already settled on 2026-12-12 (Q9 of [`2026-12-11-essentials-controls.md`](../plans/2026-12-11-essentials-controls.md)), so not asked again: fill only, no save; one opt-in hint per field; `AutofillHint` is an exhaustive enum, added to guideline 40's list. This document is task A1 of that plan, made wider: the plan covered Android only.

## 2. Goal and limits

**Goal.** An app developer adds one hint to a field. The user's password manager can then fill it. A field without a hint tells the system exactly what it tells today.

**Out of 0.1.0:**

- **Saving** a new password into the manager. It would hand the app's secret to another program. Section 9 says what a later version needs.
- **Payment cards.** More risk, and no need for sign-in.
- **Strong password suggestions on iPhone.** Flutter's source says iOS offered them only to `UITextField` (as of iOS 13.5) [12]. Flutter gets around it with a view that claims to be a `UITextField`. We do not copy that: it leans on behaviour Apple has not promised.
- **Passkeys and Android's Credential Manager.** Another API and another design.
- **One field per digit** for a one-time code. Use one field with `max_chars(6)`.

## 3. The API

One method on `TextField`, one enum, one setter for custom fields:

```rust
text_field(user)
    .placeholder("Email")
    .kind(InputKind::Email)
    .autofill(AutofillHint::Username)

secret_field(password)
    .placeholder("Password")
    .autofill(AutofillHint::Password)
```

That is the whole sign-in form. There is no group, no form object and no setting. A custom text input uses `InputConfig::with_autofill(hint)`; the field is `InputConfig::autofill: Option<AutofillHint>`, `None` by default.

| `AutofillHint` | Android hint string [5] | Apple content type [9] |
| --- | --- | --- |
| `Username` | `username` | `username` |
| `Password` | `password` | `password` |
| `NewPassword` | `newPassword` | `newPassword` |
| `OneTimeCode` | `smsOTPCode` | `oneTimeCode` |
| `Email` | `emailAddress` | `emailAddress` |
| `Name`, `GivenName`, `FamilyName` | `personName`, `personGivenName`, `personFamilyName` | `name`, `givenName`, `familyName` |
| `Phone` | `phoneNumber` | `telephoneNumber` |
| `StreetAddress` | `streetAddress` | `fullStreetAddress` |
| `City` | `addressLocality` | `addressCity` |
| `PostalCode` | `postalCode` | `postalCode` |
| `Country` | `addressCountry` | `countryName` |

Rules the API keeps:

- `Password` and `NewPassword` work only on a field that holds a secret (`InputKind::holds_secret`). On a plain field the hint is ignored and a debug build stops with a message, as `TextField::kind` does today. A filled password therefore always lands in a secret buffer.
- A secret field takes only `Password`, `NewPassword` and `OneTimeCode`.
- An email address used to sign in is `Username` with `kind(InputKind::Email)`. Apple gives the same advice [8].
- The docs say in the first line: never hint a master password or a vault entry.
- A search field ignores the hint. A multiline field takes only `StreetAddress`.

In the core, two calls for hosts:

- `App::autofill_fields(&mut Vec<AutofillField>)` writes the hinted fields that can be filled now: id, hint, box in window px, input config, focused or not. Never a value, a length or a placeholder.
- `App::autofill(id, &str) -> bool` fills one field.

**The id** is a positive number from a counter. It is given once per field and never used again in the process. It is not the accessibility id, because a field gets new accessibility ids when it is masked again (D-SEC-03), and a fill can arrive after that.

**A field can be filled** when all of these hold: it has a hint; it is attached; it is not hidden, faded out or of zero size; it is not behind a modal; it is enabled and not read-only; the app is in the foreground. This is `FocusHandle`'s rule plus three. A field scrolled out of view counts, because a password field is often pushed out by the keyboard. The rule runs when the list is made and again at the fill.

## 4. Android, step by step

Android's documentation describes this for apps with "a low-level rendering engine": give a virtual structure, report the focus, take the values [1].

1. **Before any hinted field has the focus:** nothing. No `AutofillManager` is fetched. The view is `IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS` (today it is on the default, `AUTO`) and its structure is empty.
   - The empty structure is the real guard, not the flag. From Android 14 the contents of views marked "not important" are included in the structure as well [4]. So `onProvideAutofillVirtualStructure` must itself return only hinted fields.
2. **A hinted field gets the focus** (`StartInput` with a hint). The host sets the view to `IMPORTANT_FOR_AUTOFILL_YES`, then calls `notifyViewEntered(view, id, box on the screen)`. That starts the session [2].
3. **Android asks for the structure.** One child per entry of `autofill_fields`: `setAutofillId(parent, id)`, `setAutofillHints`, `AUTOFILL_TYPE_TEXT`, `setInputType`, `setDimens`, enabled, focused, and `setDataIsSensitive(true)`. No text, no value, no placeholder. We do not call `super`: in Android's compatibility mode it would copy the accessibility tree [4].
4. **The suggestions are drawn by Android,** in the keyboard's strip or in a menu. The keyboard does not see their content until the user picks one [6]. Android compares only the parent view's id for the strip and says two virtual fields look the same to it [7]. That is a comfort limit and to check on a phone.
5. **The user picks.** Android calls `autofill(SparseArray)`. For each entry the host passes the id and the text to Rust in the same call. Rust checks everything (section 7).
6. **The user types instead.** On the first edit after entering, the host calls `notifyViewExited`, which hides the suggestions. When the field is empty again it calls `notifyViewEntered`. So Android learns "empty or not", and never the text. Native fields report their text here for filtering; we do not.
7. **The form goes away.** While a session is open, and only then, the host checks after each call whether a hinted field is left. When none is, it calls `cancel()`, which ends the session without a save [2], and sets the view back to "not important". It never calls `commit()`. Moving to the background does not cancel: the password manager's own unlock screen covers our activity in the middle of a fill.
8. **Closing the activity.** Android itself commits a session when an activity finishes, if the service asked for that [3]. With no value reported, Android has nothing to save: the save sheet needs a value for each required field [7]. The host cancels in `onDestroy` as well.

`isVisibleToUserForAutofill(id)` answers from the same list, so it is false for an unknown id. The default answers true [4].

**A finding that needs its own rule.** Android keeps every filled value in `AutofillManager.mLastAutofilledData` inside our process. `onSaveInstanceState` then writes that map, passwords included, into the activity's saved state, which goes to the system process [3]. No public call clears the map. So:

- `HostActivity.onSaveInstanceState` removes the key `android:lastAutoFilledData` from the bundle after `super`. The key is not public API, so a phone test must prove the bundle no longer holds the text.
- The map itself stays until the activity ends. We cannot wipe it. `security.md` says so.

A small tint is drawn over a filled field until its next edit, as Android asks of apps with virtual fields [4]. The field draws it with a theme colour.

## 5. iPhone, step by step

What Apple writes: AutoFill works on `UITextField`, `UITextView` and "any custom view that adopts the `UITextInput` protocol" [8]. For a custom view the system calls `insertText(_:)` or `replace(_:withText:)` [10]. Our `KeyInputView` already has both.

1. The core sends the hint with the field's editor info. `applyTraits` sets `textContentType` from it, and `nil` without a hint, as today. A move between fields already reloads the keyboard, so the bar follows.
2. The system shows its bar above the keyboard, asks for Face ID, and types the text through `insertText`. That path is built and wipes its own copies.
3. Face ID makes the app inactive. Apple warns not to remove the UI then, or the fill fails [10]. Our host masks and wipes only in `sceneDidEnterBackground`, so this fits. A test pins it.

**Limits, plainly:**

- **One field at a time.** We have one input view for all fields. To fill the user name and the password with one tap, iOS moves the first responder to each view [10], so it needs a second view. Flutter makes one view per field for this [12]. That is a later step, after somebody can watch it on an iPhone. In 0.1.0 the user taps the bar once in each field.
- **Suggestions for this app need the app's website.** The app needs the associated-domains entitlement and a file on its site [10]. Without them the user can still open the full list with the key icon. The guide explains the steps. `framebind build ios` takes its entitlements from the provisioning profile; whether that carries the domain list correctly is to check.
- **A one-time code may arrive twice** on some iOS versions: Flutter reports it on iOS 27.2 RC for custom views [12]. A commit in our core replaces the marked text, and `max_chars(6)` cuts the rest. To check.
- **An unhinted secret field may already get a password offer today.** It sets `isSecureTextEntry`, and Apple guesses the type of untagged fields [10]. Nothing leaves the app; only an offer appears. This design does not change it. The first person with an iPhone should look at it.
- **A save offer must not appear.** Flutter says saving only works for Apple's own field classes [12]. If iOS did ask, it would read bullets from us, so no secret leaves, but the user would save nonsense. To check.

## 6. Mac, Windows and Linux

**Mac.** `NSTextContentType` exists since macOS 11, but the `contentType` property belongs to `NSTextContent`, and Apple lists only its own classes for it: `NSTextField`, `NSSecureTextField`, `NSTextView`, `NSComboBox`, `NSSearchField`, `NSTokenField` [11]. `NSTextInputClient`, which our view uses, has no such property. Firefox has an open bug with the same question and no answer [13].

- What works: AppKit already puts AutoFill in our Edit menu, and it types through `insertText` (host contract, section 6). The user starts it, so it needs no hint.
- The smallest useful step: a half-day trial in which `HostView` also adopts `NSTextContent` and answers the hint. If macOS offers passwords, we keep it. If not, we remove it and write "the menu only". We do not place hidden Apple text fields over ours: that would put the secret into objects we cannot wipe.
- Tools such as 1Password's Universal Autofill find fields through the Accessibility permission [14]. Our elements give the roles but take no value (host contract, section 11), so such a tool has to type or paste. To check with one tool.

**Windows.** I found no system autofill of passwords for apps outside a browser. Microsoft's plugin model for password managers covers passkeys only [15]. What password managers do is type: 1Password's Auto-Type types the user name, presses Tab, then types the password into the active window, and warns that it can hit the wrong field [16].

**Linux.** I found no system autofill here either. KeePassXC types user name, Tab, password, Enter [17]. On Wayland it cannot see window titles, so the user picks the entry [17]. Version 2.8 types through the desktop portals [18]; the portal asks the user first [19].

**What a password manager needs from us on both:**

| Need | State |
| --- | --- |
| Typed text arrives, also text sent as Unicode and not as keys | Windows takes `WM_CHAR`. I found no test for text sent with `KEYEVENTF_UNICODE` (`VK_PACKET`). Add one. Linux takes `wl_keyboard`; fast typing with a changing keymap needs a test |
| Tab goes from the user name straight to the password | Add a test on the sign-in form |
| Accessibility roles: text field, password field, a name, the focus | The core has them. The Windows and Linux adapters (tasks W6 and L6) are not built yet |
| A value that can be set | Not offered. See below |

**Why no settable value in 0.1.0.** Microsoft's rules ask an edit control to offer a value [20], and AT-SPI has "replace the entire text" [21]. But a settable value lets any program of the same user change a field quietly, in a window that is not in front, with nothing shown. It could swap the address of a payment or put its own account into a sign-in form. Typing needs our window in front, so the user can see it. A person who uses dictation or a switch may need a settable value, so this is a real cost: it belongs to the accessibility tasks, with its own threat model, and never for a secret field.

One rule for task W6: Microsoft says that reading the value of a password field "must return an error" [20]. The core gives bullets today. Bullets tell the length.

## 7. The path of the bytes

**Android, a filled password:**

| Copy | Who wipes it |
| --- | --- |
| The password manager's process, Android's system process | Nobody we control |
| The `AutofillValue` and its Java string in our process, held by `AutofillManager` | Cannot be wiped. Stays until the activity ends |
| The saved-state bundle | We remove the entry before it leaves (section 4) |
| The UTF-16 copy in Rust | `Units` wipes it, on a refusal too |
| The UTF-8 text given to `App::autofill` | Wiped after the call, a panic included |
| The filter's copy, only when `accept` refuses a character | Wiped (`filter_outside_text`, built) |
| The secret `EditBuffer` | Wiped when replaced or dropped; its page is locked where the host has a page lock |
| The copy for `on_change` | Wiped after the call for a secret buffer |

**iPhone and Mac:** the system's `NSString` cannot be wiped. The `[UInt16]` array is zeroed after the call, then the same Rust path as typing. **Windows and Linux:** the same as typed text; the limits in `security.md` stand.

**The fill in Rust, in this order.** Any failure refuses that one field, changes nothing and logs nothing about it:

1. The host handle is alive and the app is in the foreground.
2. The id is known, and the field can be filled now (section 3).
3. The text is well-formed UTF-16 and at most `MAX_TEXT_UNITS`.
4. `secure_buffer` makes the buffer secret if the field is a secret one.
5. `filter_outside_text` runs the field's `accept` and `max_chars`, over the whole text.
6. `set_text` replaces the text. The keyboard restarts if the field has the focus.

A fill never moves the focus, never presses Enter, never submits and never reveals a masked field. If the user has already pressed "Show", the filled text is shown, as with a paste. An empty text is refused, so a service cannot clear a field.

## 8. Threat model

| Threat | Rule | What is left |
| --- | --- | --- |
| A malicious autofill service reads what is on the screen | Only hinted fields, with kind and place. No values, no labels, no other element | It learns the app's name and that a sign-in form is open. The user chose this service in the settings |
| It reads what the user types | No value is ever reported; `notifyValueChanged` is not called | It can tell when suggestions are hidden, so "empty or not" |
| It asks to save the password | Nothing to save: no values, `cancel()` and never `commit()` | None known. Checked on a phone with a service that asks |
| It sends hostile data: made-up ids, huge or broken text, a non-text value | The checks in section 7, in Rust | None known |
| It fills the wrong field, for example a password into the user name | A fill reaches hinted fields only, and `Password` only exists on secret fields | A service can still send the password as the user name. It then shows on the screen. We cannot tell the two texts apart |
| Fields are filled that the user cannot see | Hidden, faded, zero-size and disabled fields, and fields behind an element marked `Semantics::modal`, are neither listed nor filled | A field scrolled out of view can be filled. The app's author placed it there. A cover that the app draws itself and does not mark modal (a lock, a sheet) leaves the form behind it in reach; the documents tell apps to mark it (corrected on 2026-12-26 after the security review) |
| A fill arrives while the app is locked or in the background | In the background every fill is refused and not kept for later. A lock replaces the screen, so its ids are gone for good | None known |
| A fill arrives for a form that has gone | Ids are never used twice | None |
| A malicious keyboard | On Android it cannot read a suggestion before the user picks it [6]; a fill does not pass through the keyboard. A secret field gives it bullets | It can hide the suggestions. A picked text in a plain field, such as the user name, is readable to it, as when typed |
| Another app | It cannot start a fill or see the structure. Overlays: the touch filter stays | The suggestion menu is another window over ours. To check that the filter and `HIDE_OVERLAY_WINDOWS` do not break it |
| An accessibility service or a screen reader | No change: bullets for a masked secret, data-sensitive nodes on Android 14+. No text field takes a value | A revealed password can be read, as today |
| A fake app with a sign-in form | Not ours to solve. The service must check the app's signature [22]; Apple uses the website link | A careless service |
| The framework's own vault app | It sets no hint, so no session ever starts and the structure is empty. A test in the app walks its screens and asserts that `autofill_fields` is empty | On iPhone, the password offer in section 5 |
| A widget from another crate sets a hint in a vault app | The same test finds it | An app without the test |

## 9. What is reported, and when

| Moment | Android gets | Apple gets |
| --- | --- | --- |
| No hinted field has the focus | Nothing | Nothing new |
| A hinted field gets the focus | Its id and box; on request the list of section 4 | The content type of that field |
| The first edit; empty again | "Left"; "entered" | Text queries as today: a secret answers bullets |
| The form goes | "Cancelled" | Nothing |

The text of a secret field is never reported. The text of a plain hinted field is not reported either.

**Saving, after 0.1.0.** It would need: a second opt-in per form, never implied by a hint; the value handed over only when the app says "the sign-in worked"; Android's own save question to the user. It is new API that adds to this one and breaks nothing.

## 10. How it fits what exists

- **`FLAG_SECURE`** stays on. Android still builds the autofill structure of a secure window, while the assistant gets a blocked one [7]. No exception is needed.
- **Content capture** stays off, and `onProvideVirtualStructure` (the assistant) stays empty.
- **The wipe on background** stays. The password manager's unlock screen can stop our activity: the field masks, the texts are wiped, the ids stay. The fill comes back with the activity's result. To check: that it arrives after `onStart`, and not while we still refuse it.
- **Texts that change with this:** `security.md` ("autofill gets none" becomes "only the fields an app hints, with no values", plus the Java copies of section 7), `host-contract.md` sections 7 and 14.2, D-SEC-03, D-PLUGIN-10, `AGENTS.md` guideline 40, the parity rows, R-APP-5.

## 11. Cost for an app without hints

- One byte or so in `InputConfig`, and one comparison when a field gets the focus.
- No system service fetched, no listener, no work per frame, no new thread, no dependency (the hint strings are literals, not the AndroidX library).
- App size: one small Rust file, one JNI pair, one small Kotlin class. Expected at a few KB; the size check gives the number.
- A test pins that focusing an unhinted field makes no autofill call, and that listing fields allocates nothing once the buffer has room.

## 12. Tests

**Without a device** (core, widgets, host crates; Kotlin unit tests):

- Only hinted fields that can be filled are listed: one test each for no hint, hidden, faded, zero size, behind a modal, disabled, read-only, background.
- A fill is refused for: an unknown id, the id of a removed field, too long, broken UTF-16, empty, no foreground.
- A fill into a plain buffer under a secret field makes it secret first. A free-spy test finds no freed block with the text, also when the fill is refused and when the filter panics.
- `accept` and `max_chars` run. A fill does not move the focus, submit or reveal.
- `Password` on a plain field gives no hint to the host.
- An id survives a masking and is not used twice.
- Kotlin: an empty structure without hints; no child has a value, text or placeholder; no `commit` and no `notifyValueChanged` anywhere; `cancel` when the form goes; the saved state has no filled values; nothing is logged.
- Swift: the hint maps to the content type; no hint gives `nil`; becoming inactive does not mask.
- Windows: a `VK_PACKET` text reaches a secret field. Linux: fast keys across a keymap change arrive in order. Both: Tab goes from the user name to the password.

**On the maintainer's phone** (about ten minutes, over Wi-Fi):

1. With their own password manager: both fields fill, from the keyboard strip and from the menu.
2. The same with the manager locked, so its unlock screen opens first.
3. The vault app and the unhinted fields: no offer.
4. After a typed sign-in: no save question.
5. The saved state holds no filled text (a debug build prints yes or no, never the text).
   Done on 2026-12-26 with 1, on Android 17 with Proton Pass: both pass. Hardware keys within about 35 ms of the first one are lost while the menu is open; why it stays so is in the host contract, section 7.
6. A one-time code from an SMS, if the manager or keyboard offers one.

**On a Mac:** the `NSTextContent` trial; Edit > AutoFill into both fields; one tool that uses the Accessibility permission. **On an iPhone:** every "to check" of section 5. We have none.

## 13. Tasks

| # | Task | Size | After | Needs |
| --- | --- | --- | --- | --- |
| 1 | Core: the hint, the list, the ids, the fill, the tests (plan task A2) | M | the yes | the build machines |
| 2 | Widgets and gallery: `TextField::autofill`, the tint, a sign-in form on the Fields page | S | 1 | the build machines |
| 3 | Android: JNI and the Kotlin half, the saved-state rule (plan task A3) | M | 1 | **the maintainer's Mac** for Gradle, after asking |
| 4 | iPhone: the content type, the domain guide, a look at the entitlement | S | 1 | a Mac for the Swift build, together with other Mac work |
| 5 | Windows and Linux: the typing and Tab tests, and fixes if they fail | S | 2 | the build machines; GitHub's Windows machine |
| 6 | Mac: the half-day trial, then keep or remove | S | 4 | **a Mac with a person at it** |
| 7 | Security review of 1 to 4 | S | 3, 4 | nothing |
| 8 | The phone check | S | 3, 7 | **the maintainer's phone** |
| 9 | Docs, the decision entry, the changelog | S | 8 | nothing |

1 comes first. 2, 3 and 4 can then run side by side. 5 can run any time after 2. Only 1, 2, 3, 7, 8 and 9 must be done for 0.1.0. If 4 or 6 fails, 0.1.0 ships without it and the release notes say so.

## 14. Sources

All read on 2026-12-25. Android source: the `main` branch of the AOSP mirror, which can differ from the Android on a given phone.

1. Android, "Optimize your app for autofill": https://developer.android.com/identity/autofill/autofill-optimize
2. `AutofillManager` reference: https://developer.android.com/reference/android/view/autofill/AutofillManager and `ViewStructure`: https://developer.android.com/reference/android/view/ViewStructure
3. `AutofillManager.java` (`onSaveInstanceState`, `mLastAutofilledData`, `onActivityFinishing`): https://github.com/aosp-mirror/platform_frameworks_base/blob/main/core/java/android/view/autofill/AutofillManager.java and `Activity.java` in the same repository
4. `View.java` (`isImportantForAutofill`, `onProvideAutofillVirtualStructure`, `isVisibleToUserForAutofill`, `autofill`): https://github.com/aosp-mirror/platform_frameworks_base/blob/main/core/java/android/view/View.java
5. AndroidX `HintConstants`: https://developer.android.com/reference/androidx/autofill/HintConstants
6. Android, autofill with keyboards: https://developer.android.com/identity/autofill/ime-autofill
7. In the AOSP mirror: `AssistStructure.java` (secure windows), `Session.java` (`showSaveLocked`), `AutofillInlineSuggestionsRequestSession.java` (`match`)
8. Apple, "Enabling Password AutoFill on a text input view": https://developer.apple.com/documentation/security/enabling-password-autofill-on-a-text-input-view
9. Apple, `UITextContentType`: https://developer.apple.com/documentation/uikit/uitextcontenttype
10. Apple, "About the Password AutoFill workflow": https://developer.apple.com/documentation/security/about-the-password-autofill-workflow
11. Apple, `NSTextContent`: https://developer.apple.com/documentation/appkit/nstextcontent, `NSTextInputClient`: https://developer.apple.com/documentation/appkit/nstextinputclient and WWDC20 "AutoFill everywhere": https://developer.apple.com/videos/play/wwdc2020/10115/
12. Flutter's iOS text input source, comments on autofill (a third party's findings, some from iOS 13.5): https://github.com/flutter/flutter/blob/master/engine/src/flutter/shell/platform/darwin/ios/framework/Source/FlutterTextInputPlugin.mm
13. Mozilla bug 1794105: https://bugzilla.mozilla.org/show_bug.cgi?id=1794105
14. 1Password, Universal Autofill on the Mac: https://support.1password.com/mac-universal-autofill/
15. Microsoft, plugin passkey managers: https://learn.microsoft.com/en-us/windows/apps/develop/security/third-party
16. 1Password, Auto-Type on Windows: https://support.1password.com/windows-auto-type/
17. KeePassXC, Auto-Type: https://github.com/keepassxreboot/keepassxc/blob/develop/docs/topics/AutoType.adoc
18. OMG! Ubuntu on KeePassXC 2.8 (a news site, not the project): https://www.omgubuntu.co.uk/2026/10/keepassxc-2-8-auto-type-wayland
19. The Remote Desktop portal: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html
20. Microsoft, the Edit control type: https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-supporteditcontroltype
21. AT-SPI `EditableText`: https://docs.gtk.org/atspi2/iface.EditableText.html
22. `AutofillService`, package verification: https://developer.android.com/reference/android/service/autofill/AutofillService

"I found no system autofill" for Windows and Linux rests on searches and these pages. No page states it outright.

## 15. Questions for the maintainer

Answered on 2026-12-25: as recommended, all five.

1. **iPhone without a check.** We have no iPhone. May 0.1.0 ship the iPhone part marked "built, not checked on a device", filling one field at a time? *Recommended: yes.* It is small, and nothing leaves the app through it. The other way is to leave it out until somebody has an iPhone.
2. **Mac.** Is "the user picks from Edit > AutoFill" enough for 0.1.0, with a half-day trial for more? *Recommended: yes.*
3. **Windows and Linux.** Password managers type into our fields there. May we leave out a value that other programs can set? *Recommended: yes, leave it out.* It would let any program of the user change a field unseen. We look at it again for people who use dictation.
4. **What Android keeps.** After a fill, Android holds the filled password in our app's memory until the screen's activity closes, and we cannot wipe it. We can keep it out of the saved state. Is that acceptable for apps that turn hints on? *Recommended: yes, and `security.md` says it openly.* This is how Android's own class works, for any app that is filled. The vault app sets no hints, so it is not affected.
5. **The list of hints.** Sign-in, one-time code, name, email, phone and address, and no payment cards. *Recommended: yes.* Cards can be added later; since hosts must handle every hint, that is then a breaking change for people who write their own host, not for apps that only set hints.
