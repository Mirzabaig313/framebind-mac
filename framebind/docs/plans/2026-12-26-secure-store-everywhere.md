# Secure storage and app settings on all five platforms (implementation plan)

**Status:** written on 2026-12-26, corrected on 2026-12-26 after the design review and the maintainer's answers ("yes to all"), changed on 2026-12-27 by the maintainer's decision on Windows (two protections, both in 0.1.0) and by the second reader's points (the design's section 11.2). Nothing of the secure store is built. It builds the design [`../specs/2026-12-26-secure-store-everywhere-design.md`](../specs/2026-12-26-secure-store-everywhere-design.md) ("the design"; Q1 to Q8 are its section 12). It replaces the task list of [`2026-12-15-essentials-storage.md`](2026-12-15-essentials-storage.md) ("the E7 plan") for rows D2, D3, D4 and D5. What is still right in the E7 tasks is named here and not copied.

**Goal:** an app built on Framebind 0.1.0 keeps small settings and small secrets on Android, the iPhone, the Mac, Windows and Linux with one API; its developer names how strong the protection has to be, and the store refuses a platform that gives less.

**Where the work stands (keep this line current):** settings (SS-1, SS-2), the Rust half (SS-5), Android (SS-6), Linux (SS-7), Windows with the basic protection (SS-8) and Apple (SS-9) are built and reviewed. The bytes of the Windows file are approved for both protections (the design's sections 6.2 and 6.3). The folders on Linux and Windows (SS-3) are built and reviewed; the Windows ones ran on Server 2022, Server 2025 and a Windows 11 on Arm (2026-12-28). Not built: the chip (SS-8B, after a try on a real PC), the folders on Apple (SS-4), the SDK and the parts around it. What each half still has to show on a real system is in its execution note; for Windows that is a PC of a person, a domain and a Microsoft account (the design's section 11.12). "The chip" below is the PC's TPM.

## What must be in 0.1.0, and what can follow

| In 0.1.0 | After it, with no format or API break |
| --- | --- |
| Settings and the app's folders on all five platforms | Windows Hello, with fingerprint and face unlock on phones and Macs: proposed as the first thing after 0.1.0, one design for all (the design's section 10.1) |
| On Windows both protections, basic and basic plus the chip (the maintainer, 2026-12-27) | |
| The secure store on all five, with `app_only()`, `any_strength()`, `security()` and `unlock()` | The Secret portal for Flatpak (a cipher crate, its own spec) |
| The Mac's `--profile` in `framebind build mac` | StrongBox on Android |
| `NotSigned` for a Mac app with no profile | The login keychain |
| Direct-call checks on every platform | Sharing with an app extension; background access on the iPhone |

If time runs short, SS-13 (the twins' pages) can ship as "built, not measured".

**The cut line on Windows.** The chip part (SS-8B, SS-8C) is the last thing in and the first thing out. It ships only when it has run on at least one real PC with a chip (SS-8C). If it is late, 0.1.0 has the basic protection alone: `in_hardware()` answers `NoHardware` on Windows, a file of kind `02` reads as `UnknownVersion` and is kept, and the docs and the release notes say so. Adding the chip later then breaks no file and no call. Leaving it out is the maintainer's decision, since it was decided in.

**Could a virtual machine stand in for the real PC here? The maintainer's decision; not made.** For it: the same Windows, the same provider and the same calls, and only there can a chip be cleared and a disk be cloned without harm. Against it: its chip is software on the host. It shows no real times, no chip that refuses SHA-256, no weak Infineon chip and nothing about a chip that is not ready after a start or a sleep. So it proves that our logic is right, and not that it works on the PCs people have. If it is allowed, the release notes should say "tried with a virtual chip only".

The rest cannot be cut without leaving a platform out.

## Constraints

The E7 plan's "Global Constraints" and "Review Focus" hold, and those of the [plugin halves plan](2026-12-23-plugin-halves-apple-desktop.md) (its "Global Constraints", the shared steps under "Tasks", and "Files several tasks touch, and their one writer"). In short: tests first with one recorded break each; no commit, stage or push; no new outside package; every `unsafe` block with its `// SAFETY:` line; nothing logged. Added:

- **Models** (`~/.claude/model-tiers.md`): code on keys and stored formats is `opus` at `medium`; its review is `opus` at `medium`. The review is at `xhigh` for the Windows bytes (SS-0B, SS-0C), the chip (SS-8B), the wire with its engine (SS-5), the code that erases on an iPhone (SS-9) and the whole (SS-18). Never `sonnet` on SS-5 to SS-9.
- **One review and one fix round** per task. Three to four agents at a time across all lanes.
- **Machines.** Each task names its own. Nothing is built on the maintainer's Mac except Gradle and phone work, after asking, and the small try of SS-0A.
  - **box:** instabox, and Daytona when it is full, through `.superpowers/sdd/on-box.sh framebind '<command>'`.
  - **GitHub Windows:** the public test repository `desktop-test-runs` ([D-TEST-15](../decisions.md#d-test-15)). It is public: only code that will be public goes there, and the tests' secrets are fixed test bytes.
  - **Mac day:** the rented Mac, through `.superpowers/sdd/on-mac.sh`. One day, shared with the other plans; all Apple runs of this one are in SS-15. The maintainer is asked again before the rental. Nobody signs in to an Apple account there.
  - **Test Lab:** Firebase Test Lab iPhones, with the maintainer's word for the runs.
  - **the phone:** only when the maintainer says it is free.
  - **real Windows PCs with a TPM 2.0:** the maintainer's, or ones the maintainer names. It is not known yet which. SS-0D (a script, nothing built) wants two: one with a separate chip, one with the chip inside the processor. SS-8C (a finished test program) needs one. GitHub's Windows machines seem to have no TPM (the design's U9).
  - **a Windows virtual machine with a virtual TPM,** for SS-8C only and only if the maintainer allows it: the answer of 2026-12-12 was "no Windows virtual machine" ([D-DESKTOP-06](../decisions.md#d-desktop-06)). What it needs is in SS-8C.
- **Fake systems first.** Each half's logic sits over a small trait (`KeySource`, `Keychain`, `Protector`, `Chip`, `SecretService`), so the box runs every rejection case on every half. The real system is tested on its own machine.
- **A wipe by name.** The app's allocator `ZeroOnFree` zeroes freed Rust memory. It is a net under the code and no reason to leave a wipe out (the design's section 8.4). Tests that look for unwiped bytes run without it.
- **Limits** are named constants with a row in `docs/architecture.md` §14: the E7 plan's, and `MAX_BLOB_FILE_BYTES` (32,768), `MAX_SERVICE_CALL_MS` (5,000), `MAX_CREATE_PROMPT_MS` (2,000), `MAX_CHIP_LOCK_WAIT_MS` (5,000), `MAX_WORK_THREADS` (1), `MAX_UNLOCK_THREADS` (1), `MAX_SEARCH_MATCHES` (1,024). The threads `framebind-store-work` and `framebind-store-unlock` get their rows in §2.

**Sizes:** S under 150 changed lines, M 150 to 400, L over 400, tests not counted.

## Tasks

### SS-0: Desk checks (S; opus medium; no machine): done

**Done on 2026-12-27.** The answers are in the design: Android's exceptions (section 5.10), a password reset (3.3), the keyrings for a test (4.4), the numbers and rules for SS-5 (5.9), and the list of what changed (11.3). **The `-apple` crates pass `cargo clippy` on the box** for `aarch64-apple-ios` and `aarch64-apple-darwin`. Still without a source: a password reset with a Microsoft account; anything newer from Apple than the design had. The task was: reads, no code. Takes over E7-0's four items for Android. Adds: what Microsoft documents for `CryptUnprotectData` after a password reset; whether the `-apple` crates type-check on the box (`cargo clippy --target aarch64-apple-ios` and `aarch64-apple-darwin`; a library needs no link step); whether instabox may get `gnome-keyring`, KWallet and KeePassXC for tests (test tools: ask, rule 3); whether Apple says anything newer on damaged items and on uninstalls. Writes the answers into the design and closes its "unverified" marks where it can.

**Done when:** each item has a source or stays marked, and every later task knows its names.

### SS-0A: A free Apple account's profile on a Mac (S; the maintainer, with the controller; the maintainer's own Mac)

**The question:** does a free account give a Mac app the data protection keychain? Apple's table of capabilities says so (source 5 of the design); nobody has tried it. The answer decides whether the strong way on the Mac is tested before 0.1.0. No other task waits for it.

**What the maintainer does,** since it needs their Apple account, which no agent uses and which is not entered on a rented machine:

1. Open Xcode, Settings, Accounts, and add the Apple account (no payment).
2. Make a new macOS app project with any name of its own. Under "Signing & Capabilities" choose the personal team and add "Keychain Sharing" with one group.
3. Paste the few lines the controller gives: one `SecItemAdd` with `kSecUseDataProtectionKeychain`, one `SecItemCopyMatching`, one `SecItemDelete`, each result shown as a number.
4. Run it, and tell the controller the three numbers, whether `Contents/embedded.provisionprofile` is in the app, and the profile's last day.
5. Delete the project.

**What it gives:** 0, 0, 0 means that SS-10 can be tested with a real profile, by the maintainer running one command on their Mac. -34018 or no profile means that a free account is not enough: the design's section 2.1 and Q1's cost line change, and the strong way on the Mac stays "not checked" until a paid account exists. No team id, name or profile goes into a file of ours.

### SS-0B: The Windows bytes, read a second time (S; opus xhigh; no machine): done

**Done on 2026-12-26:** the second reader checked the bytes and rebuilt the example. The maintainer's yes is still open. The task comes before the maintainer is shown the bytes. A reader who did not write it takes section 6.2 of the design alone and writes the example's bytes from the words, with another tool than Python's `hashlib`. Every byte has to match. Then it looks for a file that two readers would understand differently: lengths, order, case of the id, reserved names, what "ends exactly" means. **Done when** the bytes match and each finding is in the design. **Then the maintainer is shown the bytes,** with the example and in plain words, and says yes or no.

### SS-0C: The bytes with the chip, read a second time (S; opus xhigh; no machine): done

**Done on 2026-12-27:** the second reader rebuilt the examples of both kinds from the words, and every byte was equal. No critical point. Three texts, ten important and nine minor points are worked into the design (its section 11.2 has the list). **Next: the maintainer reads the short summary in the design's section 12** and says yes or no, for both kinds.

### SS-0D: The chip, tried on real PCs before anything is built (M; the controller writes the script, opus medium; the maintainer runs it; two Windows 10 or 11 PCs with a TPM 2.0)

**The question:** does the chip's provider do what the design counts on? One open tool does it on one PC; Microsoft's pages do not say it for this provider. No other task waits for it but SS-8B. **Two PCs are wanted:** one with a separate chip, one with the chip inside the processor (Intel PTT, AMD fTPM or Pluton). With one PC only, the other sort stays "not checked".

**What the maintainer does:** opens PowerShell as an ordinary user, runs the one script the controller gives, and sends its lines back. The script installs nothing; PowerShell compiles its few calls itself. It uses throwaway names and deletes them at the end. It runs three times: once at any time, once right after a restart, once right after sleep. One more line runs as administrator: `Get-Tpm`.

**What the script records,** numbers and fixed words only:

- `Tbsi_GetDeviceInfo`'s answer and version **beside** the provider's code for the same moment (U3), and `PCP_TPM_IFX_RSA_KEYGEN_VULNERABILITY` (U11);
- making a key (RSA, 2048 bits, decrypt only), wrapping and unwrapping 32 bytes with OAEP and SHA-256, ten times each, with times (U1, U2);
- the key's public part from `BCRYPT_OPAQUE_KEY_BLOB`: `fixedTPM`, `fixedParent`, `noDA` and the key's name algorithm; `PCP_EXPORT_ALLOWED` and the export policy beside them (U5, U6, U13);
- **a key made outside and imported, both ways,** as exportable and as not exportable: the same lines for each (U5);
- in a second PowerShell process: the key opened by its name, and the same bytes unwrapped;
- the folder of the key's file, with the user's name left out (U13).

**What it gives:** U1, U2, U5 and U11 answered, most of U3 and U13, and the proof that another program can use the key. **If the unwrap fails, or a healthy PC does not know the Infineon property,** the design comes back to the maintainer before a line is written. No name of the PC, the user or the chip's serial goes into a file of ours.

### Settings and folders

### SS-1: Settings, the file and its decoder (M; opus medium; box)

**E7-1 as written** (its files, tests, breaks and fuzz target `settings_file`), with these changes: the first line of the crate's docs is the rule against secrets; each save has a temporary file with a fresh name, made with `create_new` and mode 0600 on Unix systems, and opening the settings removes old ones; the crate checks for all targets of `rust-toolchain.toml` on the box. E7-1's test `a_leftover_temp_file_is_ignored` stays.

**More tests first:** **`a_save_works_after_a_killed_save`** (a leftover temporary file, then two saves), `old_temporary_files_are_removed_at_open`, `a_temporary_file_taken_away_is_written_again`, `a_new_file_is_for_the_owner_only` (Unix), `a_link_in_place_of_the_temporary_file_is_not_followed`.

**Break:** the fresh name replaced by a fixed one (`a_save_works_after_a_killed_save` fails). **Can start now;** the coordinator adds the workspace member first.

### SS-2: Settings, open and save (M; opus low; box)

**E7-2 as written.** `app_folders()` and `TestApp::with_host_values` exist now. The Windows case: a rename over an open file can fail there, so a failed save keeps its dirty mark and `last_error()` says so. **More tests first:** `a_kill_between_write_and_rename_keeps_the_old_file` (a child process that ends itself at a test seam), `two_processes_leave_a_whole_file`. The second runs on GitHub Windows too.

**After** SS-1.

### SS-3: Folders on Windows and Linux (M; opus low; box, GitHub Windows)

**Files:** `crates/framebind-host/src/app_folders/` (new: the paths as plain functions of the environment's values, Windows' reserved names, the merge with the app's own values, `limit=folders`), `crates/framebind-linux/src/run/` (XDG variables, making folders with 0700, the owner and link checks through `rustix`), `crates/framebind-windows/src/` (`SHGetKnownFolderPath`, a module of its own on rule 9's list; the feature `Win32_UI_Shell`), `docs/guides/building-an-app.md` ("Files and folders"), `docs/host-contract.md`, `docs/architecture.md`.

**Tests first:** `xdg_defaults_come_from_home`, `a_relative_variable_is_ignored`, `no_home_gives_no_folders`, `no_app_id_gives_no_folders`, `the_apps_own_folders_win`, `new_folders_are_for_the_owner_only`, `a_folder_of_another_user_is_refused`, `a_linked_folder_is_refused`, `the_root_build_reads_the_folders`, **`a_reserved_first_part_gets_a_prefix`** (`com1.example.app`, `NUL.app`); on Windows `the_folder_is_the_local_one`, that `com1.example.app` really gets a folder, and a read of its access list, recorded.

**Breaks:** the relative check removed; the owner check removed. **Can start now,** with claude4's word for its files.

### SS-4: Folders on Apple (S; opus low; box for the plain part, Mac day)

**Files:** `crates/framebind-apple/src/folders.rs` (new, over `objc2-foundation`: the two search paths, the bundle id, the folders made through `NSFileManager`, the backup mark set at each start), `host.rs`, the guide's Apple line.

**Tests first:** the paths as a plain function; `no_bundle_id_gives_no_folders`; on the Mac `the_no_backup_folder_carries_the_mark`; the `ipa` route's required-reason check stays green, which shows that no `stat` came in. **After** SS-3 (the merge). claude1's files: with that session's word.

### The secure store

### SS-5: The Rust half, the wire and the shared engine (L; opus medium, review xhigh; box)

**E7-3 as the base,** with the design's changes. **The numbers, the order of the checks, the keeper's methods and the threads are in the design's section 5.9;** where E7-3 says something else (a status byte, a store made on any thread, no `framebind-text`), 5.9 holds. **Files:** `plugins/secure-store/rust/` (new: `src/lib.rs`, `store.rs`, `secret.rs`, `security.rs`, `strength.rs`, `error.rs`, `wire.rs`, `platform/` with the request reader, the reply writer, the engine and its trait, `fuzz_entry.rs`), `plugins/secure-store/wire-vectors.txt`, `docs/public-api/framebind-plugin-secure-store.txt`, `fuzz/` (the targets `secure_store_reply` and `secure_store_request`, their seed script).

**What it adds to E7-3:** the constructors `app_only()` and `any_strength()` with `in_hardware()`, and no `new()`; `security()` with `Readers` and `KeyHolder`; `unlock`; the errors `NotSigned`, `TooWeak`, `NoHardware`, `UnknownVersion`, `Locked`, `Refused`; `KeyHolder::Tpm`; the switches in the requests of `security` and `unlock` too; the public module `platform`, on which the Apple and desktop halves stand: a strict request reader, and `SecureStoreEngine` over a trait `SecretKeeper` (the design's table: `readers`, `has_hardware`, `security`, `look`, `count`, `put`, `get` with the strength of what it found, `delete`, `clear`, `unlock`), which checks names, sizes, the cap and the strength before the keeper stores or reads, runs the keeper on a thread of its own and `unlock` on another, and answers `Busy` to a second one and to a call behind one that ran out of time.

**The crate docs carry, in this order:** the design's table of section 1; what each answer asks of an app (5.6's second table: `None` with data is a lost key; no overwriting of a sole copy after `KeyLost`); that `get` is untrusted input on Windows and Linux, and how a vault checks a key before it encrypts with it (8.2); on Windows the two protections side by side, with "the chip does not keep other programs of the user out" right under them, the whole example of 5.8 (a doc test that compiles: the fallback, the arm for a cleared chip, the move at each start), and what a vault must not keep there; one line of advice for each error (5.6). Each has an example.

**Tests first:** E7-3's list, and: `a_weaker_store_is_refused_before_a_put` (the fake keeper saw no call), **`a_secret_kept_in_a_weaker_way_is_refused`** (the store passes, the item does not), **`delete_and_clear_work_in_a_weak_store`**, `an_unknown_switch_is_too_weak`, `unknown_does_not_pass_as_hardware`, **`no_hardware_is_said_by_its_own_error`** (for put and get, and never as `TooWeak`), `app_only_is_checked_before_in_hardware`, `security_and_unlock_carry_the_switches`, `unlock_of_a_weak_store_shows_nothing`, `security_answers_with_an_unknown_switch`, **`a_key_not_made_yet_is_not_no_hardware`** (the keeper has hardware, its `security` says `NotMade` or `Unknown`, and the put goes on), `the_checks_come_in_the_designs_order` (a table of requests with two faults each), `every_message_starts_with_the_version`, `another_version_is_unavailable_and_never_none`, `a_panic_in_the_keeper_is_unavailable`, `a_store_works_from_a_worker_thread`, **`a_put_takes_the_strength_of_its_own_store`** (a secret under hardware, then a put by `any_strength()`), `a_store_that_asks_for_less_reads_both`, **`an_unknown_version_is_kept`** (a put answers `UnknownVersion` and the keeper's secret is still there; `delete` removes it), **`the_docs_example_survives_a_cleared_chip`** (a fake keeper with a dead key and two names), `the_docs_example_moves_a_basic_secret`, `a_put_never_prompts`, `a_locked_store_answers_locked`, `unlock_waits_without_a_deadline`, `a_put_runs_while_unlock_waits`, `a_second_unlock_is_busy`, `a_cancelled_unlock_dismisses_the_prompt`, **`a_call_after_a_timed_out_one_is_busy_at_once`** (`unlock` too), `a_late_secret_is_wiped`, `cancel_and_close_return_while_the_keeper_blocks`, `a_new_name_past_the_cap_is_full`, `an_old_name_at_the_cap_is_replaced`, `an_error_deletes_nothing`, `no_half_answers_unavailable`, and a `compile_fail` example that `SecureStore::new()` does not exist. One more: the engine answers `TooWeak` to `app_only()` whenever the store says `AnyProgramOfTheUser`; only a build for the simulator passes, by the engine's own `cfg`.

**Breaks:** the strength check moved behind the put; the check of the found item removed; the wipe of a dropped `Secret` removed; `unlock` run on the call's own thread; `NoHardware` worked out from `security`'s answer. **Done when** the tests pass, both fuzz targets run 600 s with no finding, and the review has read the crate docs against the design's section 8.

**After** SS-0.

### SS-6: The Kotlin half (L; opus medium, review medium; the maintainer's Mac for Gradle, after asking)

**E7-4 as written:** its key, blob, files, tests and breaks. Changes, two of them to approved behaviour (the design's section 11): `in_hardware` reads `KeyInfo` after the key is made, answers `NoHardware` for a software key, new or old, and a key just made is deleted then; before the first unlock every call is `Locked`, asked of `UserManager.isUserUnlocked()` and not of the Keystore; each exception becomes what the design's section 5.10 says; the numbers, the order of the checks and `Busy` behind a call that ran out of time are those of section 5.9; `SECURITY` answers two bytes; `UNLOCK` answers whether the Keystore can be used; `delete` and `clear` look at no strength. **More tests first:** `aSoftwareKeyIsNoHardwareWhenHardwareIsAsked`, `anOldSoftwareKeyIsNoHardwareToo`, (if the maintainer says yes to `UnknownVersion` here: `anUnknownVersionIsKept` in place of the two `...IsCorrupt` tests of E7-4) `aTooWeakNewKeyIsDeleted`, `aTooWeakOldKeyIsKept`, `aSecretUnderAWeakKeyIsNotRead`, `clearWorksWithATooWeakKey`, `beforeTheFirstUnlockIsLocked`, `eachExceptionBecomesItsAnswer` (the table of 5.10, over the seam), `aFailureKeptByUpdateAadIsRead`, `aCallBehindAStuckOneIsBusy`, `anUnreadableLevelDeletesTheNewKey`. The first test of all runs what 5.10 read in the JDK: no such provider on the JVM, and a random IV of 12 bytes.

**From the review of the Rust half:** `wire-vectors.txt` has what a half does that no line shows; each point gets a test. A call behind one that somebody waits for waits its turn; `Busy` is only for one behind a call that nobody waits for any more. `aPutCancelledBeforeItStoresStoresNothing`, `anUnlockRunsBesideAnotherCall`, `aStoredSecretOfAWrongSizeIsCorrupt`, `noneIsSaidOnlyWhenNothingIsThere` (a second look at the file), `deleteAndClearAreNeverRefusedForTheStrength`, `aNameIsNotUsedBareAsAFileName`. Two activities in one process can each have a half, so what guards the store is one for the process.

**After** SS-5.

### SS-7: The desktop crate, and Linux over the Secret Service (L; opus medium, review medium; box)

**Files:** `plugins/secure-store/desktop/` (new crate: `src/half.rs`, `src/app_id.rs` (the id in lower case), `src/service/` (Linux, no `unsafe`), `src/service_rules.rs` (decoders and the search table as plain functions), tests with a fake service on a private bus, taken from `crates/framebind-portal/tests/fixture/`), `crates/framebind-portal/src/connection.rs` (a connection that does not call the portal), the public-API records.

**What it builds:** the design's section 4.2: one connection for the half's life, a session with `plain`, the search table, create with `replace`, the clean-up of doubles, the bounded prompt of a new item, `unlock` over every locked collection and item, the name's owner checked, a new session after the service restarts.

**Tests first:**
- *No store:* `no_bus_is_unavailable`, `no_service_is_unavailable`, `no_plain_transfer_is_unavailable`, **`nothing_is_written_to_disk_without_a_service`** (an empty home folder is still empty).
- *Search:* **`no_match_with_a_locked_collection_is_locked`** (for `get` and `delete`, and for `put` when the default collection is not open), `a_put_beside_a_locked_second_collection_is_stored`, `with_nothing_open_nothing_is_searched`, `clear_beside_a_locked_collection_says_so`, `no_match_and_nothing_locked_is_none`, `one_open_and_one_locked_match_is_locked`, `the_newest_of_two_open_matches_wins`, `two_equally_new_different_matches_are_corrupt`, `another_apps_item_is_not_found`, `ids_in_another_case_are_one_app`.
- *Writing:* **`two_puts_of_a_new_name_leave_one_item`** (two connections), `a_put_removes_the_doubles`, `two_writers_without_replace_leave_one_item`, `a_kill_between_store_and_cleanup_keeps_the_new_value`, **`delete_removes_every_match`**, `the_content_type_is_never_text`.
- *Prompts:* `a_new_item_with_a_silent_prompt_is_stored` (KeePassXC's way), `a_new_item_whose_prompt_waits_is_locked_and_dismissed`, `a_dismissed_prompt_is_refused`, `a_cancel_sends_dismiss`, **`a_service_that_dies_during_a_prompt_is_unavailable`**, `no_default_collection_is_locked_until_unlock`.
- *Hostile service:* `a_reply_from_another_sender_is_dropped`, `a_service_that_changed_owner_gets_no_secret`, `a_reply_of_a_wrong_type_is_corrupt`, `an_empty_value_is_corrupt`, `a_secret_past_the_cap_is_refused`, `a_service_that_never_answers_times_out`.
- *The rest:* `calls_share_one_connection`, `in_hardware_is_no_hardware`, `a_bad_app_id_is_refused`, `security_says_any_program_can_read`.

**Breaks:** the owner check removed; the `app` attribute left out of the search; the locked-collection rule removed. **Then, with real services** if the maintainer says yes (the design's section 12, point 4): GNOME Keyring, KWallet and KeePassXC in a container image of their own, each under `dbus-run-session` with an empty home folder and started as the design's section 4.4 has it, ignored by default. The first step looks whether the box can run a container (`command -v podman`). The checks: put, get, restart of the service, get; two puts of a new name; bytes 0 to 255 come back unchanged; what KWallet writes into its attributes file, recorded.

**From the review of the Rust half:** `check_half` of `platform::testing` over the fake service (its `Bench::step` at each call on the bus). `has_hardware` is `CertainlyNone`; `security` answers the `KeyHolder` alone; what `unlock` shares with the other calls is behind a `static` lock, since a second half can be made while an `unlock` of the first one waits.

**After** SS-5.

### SS-8: Windows, the basic protection over DPAPI (L; opus medium, review medium; box for the logic, GitHub Windows)

**Only after SS-0B and the maintainer's yes to the bytes of kind `01`.** It stands by itself and can ship by itself: until SS-8B is in, `in_hardware()` answers `NoHardware` here. The reader looks at the first six bytes and hands the rest to the kind, so that SS-8B adds a kind and changes no line of this one's bytes. It judges those bytes first: an unknown version or kind is `UnknownVersion`, whatever the size, and a put leaves such a file alone. **Files:** `plugins/secure-store/desktop/src/blob/` (section 6.2 as plain functions over a `Protector` trait, with the fixed vector as a test file), `src/blob_files/` (names, fresh temporary files, sync, rename, the sweep), `src/dpapi/` (Windows, the crate's only `unsafe`: `CryptProtectData`, `CryptUnprotectData`, `BCryptHash`, `LocalFree`, `SHGetKnownFolderPath`), `fuzz/` (`secure_store_blob`).

**Tests first** (fake protector, box):
- *The bytes:* `the_fixed_vector_is_written_and_read` (entropy, digest input, digest and `P`).
- *Damage, each `Corrupt`:* `a_flipped_byte_is_corrupt` (each region), `corrupted_output_that_opens_is_corrupt`, **`an_empty_file_is_corrupt`**, **`a_cut_file_is_corrupt`** (at every length of a short file), **`trailing_bytes_are_corrupt`** (outside and inside), **`an_inner_length_that_lies_is_corrupt`** (too long, too short, the largest `u32`), **`an_inner_secret_past_the_cap_is_corrupt`**, `version_and_kind_zero_are_corrupt`, `a_file_past_the_cap_is_not_read`.
- *A newer app's file:* **`an_unknown_version_is_unknown_version`** (`02`, `ff`; of 1 byte, of any size, over the cap), **`an_unknown_kind_is_unknown_version`** (`02` until SS-8B, `03`, `ff`), **`a_put_leaves_a_newer_apps_file_alone`**, `delete_and_clear_remove_it`.
- *Mix-ups:* `a_file_renamed_to_another_name_is_corrupt`, `a_file_of_another_app_is_corrupt`, `an_id_in_another_case_opens_it`, `a_reserved_windows_name_works` (`nul`, `con`, `com1`, also as the id's first part), `in_hardware_is_no_hardware` (until SS-8B).
- *Errors:* `codes_13_and_87_are_corrupt`, `a_bad_key_state_is_key_lost`, **`every_other_code_is_unavailable`** (0x80090345 among them), `a_file_that_does_not_open_is_kept`.
- *Files:* `a_put_then_get_returns_the_secret`, `a_failed_write_keeps_the_old_value`, `a_killed_put_keeps_the_old_value`, **`a_put_works_after_a_killed_put`**, `a_temporary_file_taken_away_is_written_again`, `the_sweep_leaves_another_processs_file`, `clear_removes_every_file`.
- *Memory:* `the_opened_buffer_is_wiped_before_its_free`, **`the_buffers_given_to_protect_and_digest_are_wiped`**, without `ZeroOnFree`.

**On GitHub Windows:** the same with real DPAPI; the wrong entropy; whether DPAPI itself notices trailing bytes, recorded; a second local user, made for the test and removed after, cannot open the file; that user's password changed by the user (the file still opens) and reset by an administrator (the code recorded: this confirms or corrects 0x8009000B, with the design); two processes write one name 100 times each; the folder's access list, recorded; how many bytes DPAPI adds, recorded (the reviewer expects about 230); the code DPAPI gives for a file of another user and for a missing master key, recorded (a clear one is mapped to `KeyLost`). **One step more, for SS-8B:** `Get-Tpm | Select-Object TpmPresent, TpmReady, LockoutCount` and `tpmtool getdeviceinformation`, and the code of opening the chip's provider there, recorded (the design's U3 and U9).

**From the review of the Rust half:** `check_half` over the fake protector and folder. The engine takes turns for every half in the process; the sweep, and what `unlock` shares with the other calls, are behind a `static` lock. After a `None` the engine asks `look`, so `look` sees a file that a get does not open. A name is never the file's name as it stands (`a.` is `a`, `nul` is a device). A put that fails with `Io` may have stored.

**Breaks:** the digest check removed; the name left out of the entropy and of the digest; the length check at the end of the file removed. **After** SS-7 (the crate).

### SS-8B: Windows, basic plus the security chip (L; opus medium, review xhigh; box for the logic, GitHub Windows)

**Only after SS-0D and the maintainer's yes to the bytes of kind `02`.** **Files:** `plugins/secure-store/desktop/src/blob/chip.rs` (section 6.3 as plain functions), `src/chip/` (the rules of section 3.5 over a trait `Chip`: is there one, open, public part, make, wrap, unwrap, delete), `src/chip/state.rs` (the table of what may be deleted or replaced, as one function; the closed list of codes, **empty until SS-0D or SS-8C has seen a code**), `src/chip/opaque_blob.rs` (the strict reader of the key's public part), `src/chip/lock_file.rs`, `src/cng/` (Windows, `unsafe`: `NCryptOpenStorageProvider`, `NCryptOpenKey`, `NCryptCreatePersistedKey`, `NCryptSetProperty`, `NCryptGetProperty`, `NCryptFinalizeKey`, `NCryptEncrypt`, `NCryptDecrypt`, `NCryptExportKey`, `NCryptDeleteKey`, `NCryptFreeObject`, `BCryptGenRandom`, `BCryptGenerateSymmetricKey`, `BCryptEncrypt`, `BCryptDecrypt`, `BCryptDestroyKey`), `src/tbs/` (Windows, `unsafe`: `Tbsi_GetDeviceInfo`), the target `secure_store_blob` with kind `02` and the opaque blob's reader.

**No new package. One more feature of the `windows` crate we have: `Win32_System_TpmBaseServices`** (allowed on 2026-12-27), for `TPM_DEVICE_INFO` and its constants. The function itself is looked up in `tbs.dll` at run time (`LoadLibraryExW` from System32 and `GetProcAddress`, as `framebind-windows` does for the compositor's clock): the crate's own call would bind the DLL at the program's start, and Chromium loads it late because an app without it does not start (the design's source 55). No DLL or no function is `Unavailable`.

**Tests first** (fake chip, fake GCM that knows the vector's input and output only, box):
- *The bytes:* `the_chip_vector_is_written_and_read` (entropy, associated data, `I`, `C`, `T`, `P`, the key's name), **`the_basic_vector_has_not_moved`**.
- *Damage:* `a_cut_inside_is_corrupt` (every length from 0 to 316), `a_longer_inside_is_corrupt`, `a_wrong_tag_is_corrupt_and_the_output_is_wiped`, `an_unwrapped_key_of_another_length_is_corrupt`, **`a_damaged_wrap_under_a_good_key_is_corrupt`** (the fresh value unwraps), `a_failed_unwrap_and_a_failed_fresh_value_go_by_the_list`, `kind_three_is_unknown_version`.
- *Kinds:* **`a_basic_file_marked_as_chip_does_not_open`** and the other way round, **`a_basic_file_is_too_weak_for_a_store_with_hardware`**, `no_file_is_none`, `any_strength_reads_both_kinds`, `a_move_to_the_chip_replaces_the_file_in_one_step`, `a_failed_move_keeps_the_basic_file`, `a_basic_put_over_a_chip_file_makes_it_basic`.
- *Is there a chip:* **`only_a_certain_answer_is_no_hardware`** (a table: 0x8028400F, version 1, the Infineon property 1 and 2, 0x8029041F), **`not_ready_is_unavailable`** (0x80090030 and 0x80290401 from the provider, every other answer of the service, version 0, no DLL, a property that cannot be read), `a_chip_that_refuses_sha256_is_no_hardware_and_its_key_is_deleted`, `the_refusal_is_remembered_for_the_run`, `nothing_falls_back_by_itself`.
- *The key:* `a_get_never_makes_a_key`, `a_basic_store_never_asks_the_chip`, **`a_planted_key_is_not_used`** (`fixedTPM` or `fixedParent` missing), `a_cut_or_lying_opaque_blob_is_unavailable`, `a_key_of_another_size_or_kind_is_not_used`, **`a_put_on_a_dead_key_is_refused_before_the_file_changes`**, `another_key_is_key_lost`, `after_clear_a_put_makes_a_new_key`.
- *What may be deleted or replaced:* **`the_state_table_is_the_designs`** (every row of the design's table, key and files, against a fake that counts deletes and overwrites), **`a_code_off_the_list_deletes_and_replaces_nothing`** (all other codes), `the_never_dead_codes_are_not_on_the_list`, `a_dead_key_with_no_files_is_replaced`, **`a_dead_key_with_files_is_kept`** and the same for a file of an unknown version, of an unknown kind and one that cannot be read, `a_basic_file_does_not_hang_on_the_key`, `a_temporary_file_does_not_count`, `a_folder_that_cannot_be_listed_is_unavailable`, `a_new_key_is_never_made_over_an_existing_one`.
- *Processes and time:* **`two_first_puts_make_one_key`** (two processes, real lock file), `a_killed_process_frees_the_lock`, `a_clear_waits_for_a_put_under_the_chip`, **`a_get_during_anothers_clear_reads_the_file_again`**, `a_put_that_makes_a_slow_key_times_out_then_is_busy_then_works`, `unlock_makes_the_key_without_a_deadline`.
- *`clear`, `security`, `unlock`:* `clear_deletes_the_key_before_the_files`, `clear_finds_the_key_without_the_lock_file` (a file of kind `02` is there), `clear_without_a_chip_deletes_the_files_and_leaves_the_key`, `a_key_that_cannot_be_deleted_is_said_after_the_files_are_gone`, `security_of_a_dead_key` (`Tpm` when it opens, `Unknown` when it does not), `unlock_of_a_dead_key_does_what_a_put_does`.
- *Memory:* **`every_copy_of_the_data_key_is_wiped`** (made, unwrapped for the trial, unwrapped for a read, the fresh value), without `ZeroOnFree`.
- *The provider:* `only_the_chips_provider_is_named_outside_tests` (reads the sources).

**From the review of the Rust half:** `check_half` again with the fake chip (`Planted::InHardware`, `Planted::WithoutItsKey`). `Hardware::CertainlyNone` only for the design's certain answers. The chip's key is made and tried under the process's `static` lock and then under `chip.lock`, in this order, since an `unlock` of one half can run beside a put of another.

**On GitHub Windows,** which seems to have no chip: the same code with "Microsoft Software Key Storage Provider" in the provider's place, from tests only. It runs every call but the chip's own properties and the opaque blob, and gives the real GCM against the vector, a flipped bit in each region, 100 puts from each of two processes, and a direct program that opens the file with the key's name. **`cng_opens_a_wrap_made_by_openssl` and the other way round:** a fixed test key and one `W` made by OpenSSL (`rsa_oaep_md` and `rsa_mgf1_md` SHA-256, no label), both kept as a test file, which pins `W`'s form for ever. Without a chip: `NoHardware` with the real provider, and the service's and the provider's codes recorded.

**Breaks:** the kind left out of the associated data and the entropy; the trial before the rename removed; the check for a planted key removed; the lock removed; `NoHardware` answered for 0x80090030; an unlisted code taken for a dead key; the "no file hangs on it" rule removed. **After** SS-8. **The coordinator** adds `cng` and `tbs` to rule 9's list.

### SS-8C: The chip on a real PC, and in a virtual one (M; opus medium; a real Windows PC with a TPM 2.0 and, if allowed, a virtual machine; with the maintainer)

A test program built on GitHub Windows (x86-64, and Arm for a virtual machine on an Apple Mac), which the maintainer downloads and starts as an ordinary user. It uses names of its own, prints one line for each check with numbers only, and removes its keys and files at the end. No app of the user, and not the real chip's state, is touched.

**On the real PC:**

- put, get, restart of the program, get; 10 timed runs of making the key, put and get at 32 bytes and 16 KiB, beside a direct call (rule 17);
- a second program with nothing from us **opens the key by its name and reads the secret, plants one that `get` returns, and deletes the key:** all must succeed, since they prove the docs' "not stopped" lines;
- a key made outside and imported under our name is refused, both ways (U5); a byte of the key's file changed: the codes of open, use, make, and make over it (U4); two processes that finish one name at once, without the lock (U7);
- put and get right after a restart and right after sleep (U3); `Get-Tpm` before and after 100 unwraps of wrong bytes (U6), as administrator; no window appears at any point.

**In the virtual machine,** since both would harm a real PC (a clear removes Windows Hello and can lock BitLocker):

- **the chip cleared,** then get, put, the example's `save` and `load`: the codes for the closed list (U4), and the example works again after a sign-in;
- **the disk cloned, the clone given a new virtual TPM, the same user and password:** basic secrets open in the clone, those under the chip do not. This is the proof of "a copy of the disk, with the password" in the design's table 3.6;
- a copy of the whole machine **with** its virtual TPM, recorded: there the secret is expected to open (the docs' line on virtual machines).

**What the maintainer needs for it** (each to be allowed first; it changes the answer of 2026-12-12):

| | On the Mac there is | On a Windows 11 Pro PC |
| --- | --- | --- |
| The program | UTM, approved for the Linux machine ([D-TEST-14](../decisions.md#d-test-14)); its [release notes](https://github.com/utmapp/UTM/releases/tag/v4.3.2) name a TPM 2.0 for Arm machines. Parallels has a virtual TPM too, costs money, and advises against cloning a machine with it (search extract) | Hyper-V, a part of Windows 11 Pro ([Microsoft's requirements page](https://learn.microsoft.com/en-us/windows/whats-new/windows-11-requirements)) |
| Windows | Windows 11 for Arm, with a licence for the machine | Windows 11, with a licence for the machine |
| Disk | 64 GB or more, Windows 11's own minimum, and the same again for the clone while it exists | the same |
| What it shows | Windows on Arm too | the PC's own kind of processor |

Whether UTM lets a clone get a new TPM in a few clicks was not tried.

**Done when** each line is in `benchmarks/results/desktop/<date>-secure-store-chip.md`, the confirmed codes are on SS-8B's closed list, and the design's section 3.7 is closed or marked. **If no virtual machine is allowed,** the list has only what a changed key file shows, a cleared chip answers `Unavailable` until its code is known, and the docs say "not checked". **Not reachable in either:** a new mainboard, a firmware update, a new processor, a chip that refuses SHA-256. **After** SS-8B; before SS-18.

### SS-9: Apple over the Keychain (L; opus medium, review medium, **the erase code at xhigh**; box for the logic, Mac day)

**Files:** `plugins/secure-store/apple/` (new crate: `src/half.rs` (the extension check among it), `src/items.rs` (queries and the mapping of results over a `Keychain` trait), `src/first_run/` (section 2.4, compiled for the iPhone and its tests only), `src/keychain/` (the only `unsafe`: `SecItem*` and the constants), `[package.metadata.framebind.apple] frameworks = ["Security"]`), its public-API record.

**Tests first** (fake keychain and a fake folder, box):
- *Items:* `a_put_updates_before_it_adds`, `an_item_added_meanwhile_is_updated`, **`an_update_writes_the_accessible_class_too`**, `no_entitlement_is_not_signed`, **`nothing_ever_names_the_login_keychain`** (every query has the data protection switch), `a_locked_phone_is_locked`, **`a_damaged_item_reads_none`**, `another_apps_item_is_not_found`, `every_query_turns_icloud_off`, `every_item_is_for_this_device_only`, `clear_deletes_every_item`, **`an_app_extension_is_refused_before_the_first_run_rule`**, `the_simulator_says_any_program_can_read`, `the_simulator_has_no_hardware`.
- *The first run:* `a_new_install_erases_old_items`, `a_marker_keeps_the_items`, **`an_existing_pending_file_goes_on`**, `a_folder_that_cannot_be_read_erases_nothing`, `a_pending_file_that_cannot_be_made_erases_nothing`, **`a_failed_delete_writes_no_marker`**, `nothing_to_delete_is_success`, **`the_marker_and_its_folder_are_synced_before_a_put`** (the fake folder records the order), `a_marker_found_is_synced_before_the_first_put`, `a_missing_folder_is_made`, `two_first_calls_erase_once`, `a_kill_at_each_step_ends_well` (every step, then a new run), `an_update_of_the_app_erases_nothing`.
- *Not there:* a check of the built library for the Mac and Catalyst that it holds no erase rule (`nm`, in the Mac day).

**From the review of the Rust half:** the half says nothing about `app_only`: the engine lets a simulator build pass by itself. `check_half` over the fake keychain (`Planted::Damaged` does not occur: `plant` answers `false`). **The lock of the first-run rule is a `static`:** the scene can end and come back in one process, and an `unlock` of the first half can still run then. Its test: `two_halves_run_the_first_run_rule_once`.

**Breaks:** "not found" widened to every open error; the bundle id left out of the service; the sync moved behind the put. **Real runs:** SS-15 and SS-16. **After** SS-5.

### The parts around it

### SS-10: The SDK (M; opus medium, since it signs with entitlements; box, Mac day)

**Files (claude2's):** `crates/framebind-cli/src/add/halves.rs` (the secure store's row: its Kotlin class, its two half lines, the note on Mac signing), `src/arguments/`, `src/apple/signing.rs`, `profile.rs`, `routes.rs` (`build mac` and `run mac` take `--profile` with `--sign`: the profile at `Contents/embedded.provisionprofile`, its entitlements through the code the iPhone build uses, the Mac's key `com.apple.application-identifier`).

**Tests first,** on the tool's fake system:
- the profile's place and the signing order; a profile of another app id, of another team, or for the iPhone is refused; `--profile` without `--sign`, and with an ad-hoc signature, is refused;
- **`a_mac_build_with_a_profile_has_the_hardened_runtime`**, debug and release, read back from the signature after signing; a build where it is missing fails;
- **`a_release_refuses_get_task_allow`** and **`a_release_refuses_runtime_exceptions`** (each `com.apple.security.cs.*` key), also when the profile brings them; **a debug build names them in one line** and goes on;
- no identity, team or profile content in any output or log; the entitlements file is gone after a failure.

**Can start now,** with claude2's word; the row after SS-9. **With a real profile:** only if SS-0A worked, run by the maintainer on their Mac: the store answers there, and a second program without the entitlement gets nothing.

### SS-11: Publishing (M; sonnet medium; box, the maintainer's Mac for Gradle)

**E7-5 for four crates and the Gradle module:** licences, READMEs, metadata, `cargo package --list`; each README says in its first lines what the platform does not protect. **After** SS-6 to SS-9.

### SS-12: The gallery (M; opus low; box, Mac day, the maintainer's Mac for Gradle)

**E7-6 as written,** on every platform: the Settings card, the Secure store card with fixed test bytes, `readers` and `key` in words, a choice between `app_only`, `any_strength` and `any_strength` with `in_hardware`, a button for `unlock`. The halves' lines in `framebind-gallery-apple` and `framebind-gallery-desktop`. **More tests first:** `a_refused_store_says_why`, `an_unsigned_mac_app_says_not_signed`, `no_store_shows_unavailable_and_keeps_nothing`, `no_hardware_says_so_and_keeps_nothing`. **After** SS-2 and SS-6 to SS-9.

### SS-13: The twins (M; opus low; the maintainer's Mac for Gradle, Mac day)

**E7-7 as written** for the Compose twin's Storage page; a small Storage page in the SwiftUI twin over `UserDefaults` and `SecItem`. **After** SS-6 and SS-9 (names).

### SS-14: Direct calls on Linux and Windows (M; opus medium; box, GitHub Windows)

**Rule 17** (the design's section 9). Test programs beside each half: on Linux a direct `zbus` client writes an item that the half reads, and the other way; on Windows a direct `CryptUnprotectData` opens the half's basic file (the chip's direct call is in SS-8B and SS-8C). Then a second program of the same user, with nothing from us, **reads the secret, and plants one that `get` returns**: both tests must succeed, since they prove the docs' "not protected" lines, and they fail if someone changes the claim. 10 timed runs each at 32 bytes and 16 KiB. Results in `benchmarks/results/desktop/<date>-secure-store.md`. **After** SS-7 and SS-8.

### SS-15: The Mac day (M; opus medium; the rented Mac, after the maintainer's yes)

One rental, shared with the other plans' Mac work. Prepared before it starts: every crate checks on the box, and the commands are in one script. In this order:

1. Clippy and tests of SS-4, SS-9, SS-10, SS-13 on the Mac; the Apple lines of "Verify a change".
2. `build-apple.sh` routes `mac --check`, `catalyst --check`, `ipa`, `sim`, with the required-reason check, and the check that the Mac and Catalyst libraries hold no erase rule.
3. **Ad hoc signed:** every call answers `NotSigned`, on the Mac and Catalyst, no window appears, and the login keychain holds nothing of ours.
4. `build mac --profile` as far as it goes with no account: the refusals, the hardened runtime read back from an ad-hoc signed build.
5. The simulator, if a runtime is installed there: put, get, the first-run rule, what `security()` says, the Swift direct call with times.

**After** SS-4, SS-9, SS-10, SS-12, SS-13.

### SS-16: iPhones in Test Lab (M; opus medium; Test Lab)

Test Lab signs the app with a team of its own (seen in the [probe of 2026-12-24](../../benchmarks/results/apple/2026-12-24-testlab-live-activity-probe.md)), so the data protection keychain is expected to work there; that is this task's first question. Through the gallery's card and `scripts/lab-live-activity.sh`'s way of building a test bundle: put, get, restart of the app, get; the direct Swift call reads the half's item and the other way; the first-run rule with items left by a first run whose marker the test removes, and with a pending file left behind; the class of an item after an update; times. **Not reachable there:** a locked phone (a test cannot press the side button), a real uninstall within one run, and "Offload App". They stay "not checked" in the docs. **After** SS-15.

### SS-16B: Android on emulators, and Test Lab (S; opus low; the maintainer's Mac or a Linux machine with KVM, after asking; Test Lab with the maintainer's word)

**The first real Keystore calls of the Android half.** The test app is in the plugin's own module (`plugins/secure-store/android/src/androidTest`, platform classes only) and `scripts/lab-secure-store.sh --serial emulator-<port>` runs it with no person. Two emulators: API 30 and API 36, each with a "Google APIs" or plain image, which has `su`; a "Google Play" image has none, and row 8 is then skipped.

| | What it has to show | Where it runs |
| --- | --- | --- |
| 1 | a put, a force stop, a get, with 1 byte and 16 KiB | `restart` |
| 2 | a put is not `Io`: a folder can be synced and a file locked through `FileChannel` | every row |
| 3 | `KeyInfo` of the key, looked up beside the store: 256 bits, GCM, no padding, no user asked, and the level that `security` says | `one-run` |
| 4 | an IV of the app's own is refused | `one-run` |
| 5 | `in_hardware`: stored under hardware, or `NoHardware` with no key left | `one-run` |
| 6 | the files are under `no_backup` and nowhere else | `one-run` |
| 7 | a changed byte is `Corrupt`; a file put back after `clear` is `KeyLost`, and `Corrupt` once a new key is there. The app changes its own files, so `run-as` is not needed | `one-run` |
| 8 | the Keystore's service killed during gets and puts: never `KeyLost`, `Corrupt` or none, and the secret is read after it. On API 30 this is the check of a null from `getKey` | `keystore` (root) |
| 9 | a full disk: `Io` with the old secret or the new one, and no file left behind | `full-disk` |
| 10 | two processes at the first put, 20 rounds: one key, and each reads what both stored | `one-run` |
| 11 | the app killed 20 times in a loop of puts | `kills` |
| 12 | a put right after a reinstall, and a get a minute later: the package manager's late deletion of the old key | `reinstall` |
| 13 | a second user sees nothing of the first one's | `second-user` |
| 14 | an update of the system | none: see SS-17 |

**Test Lab:** rows 1 to 7 and 10 on a real phone, with the times of 10 puts and gets at 32 bytes and 16 KiB: the same APK, whose instrumentation runs `one-run` when no step is named (the get of row 1 without the force stop). **After** SS-6.

### SS-17: The phone session (M; opus medium; the phone, with the maintainer's word)

**E7-9 as written,** plus: `app_only().in_hardware()` passes on the Poco; a locked phone after its first unlock still reads (the documented limit); the screen lock removed, and changed, and the secrets still read; a get after the next update of the system. **After** SS-12 and SS-13.

### SS-18: The whole, reviewed for security (M; opus xhigh; no machine)

One reviewer who built nothing reads the five halves together against the design's section 8: the same error for the same case on each platform; no path to a weaker store but the simulator build (the design's section 2.5); each line of the "what never happens" list with its test; the design's table 3.6 against SS-8C's lines; the state table of the design's section 3.5 against the one function that decides; each "not protected" cell in the docs; the three rules an app has to follow (`None` with data, no overwriting, untrusted `get`) in the crate docs and the guide; `unsafe` against its header. One fix round. **After** SS-5 to SS-10 with SS-8B and SS-8C, and SS-14 to SS-16; the phone session may follow.

### SS-19: The guide and the records (M; sonnet medium for the text, opus low for `security.md`)

**E7-8 and E7-10,** for five platforms: the guide's "Storage" part with the table of the design's section 1 at its top, "what a vault does on Windows and Linux" with the check of a key against its account and what a vault must not keep there (the design's 5.8, with CVE-2023-27706), **"Windows: basic, or with the security chip"** (what a TPM is in two sentences, the two lines of code, the design's table 3.6 with its note on the page file and disk encryption, the whole example of 5.8, `unlock` once at set-up, what the user notices, `clear` once more after the chip was off), "when a secret is gone", the Mac signing steps for a free and a paid account, and the database recipe with its build check (approved, E7 Q11); `docs/security.md` (its line on "no encryption and no key storage", a section with the threat table); `docs/decisions.md` (entries for Q1 to Q8 and for the decision of 2026-12-27; D-DESKTOP-06's line has it already); `docs/host-contract.md`, `status.md`, `roadmap.md`, `flutter-parity.md`, `desktop-parity.md`, `docs/README.md`; the release notes' lists of limits. `AGENTS.md` through the coordinator: map rows, rule 9's list, rule 12's list, guideline 22, the package lists of the clippy lines, the fuzz row. **After** all.

## Order and parallel work

| Task | Size | Model | Starts after | Waits for | Machine |
| --- | --- | --- | --- | --- | --- |
| SS-0 Desk checks | S | opus medium | done 2026-12-27 | | none |
| SS-0A A free Apple account | S | the maintainer, the controller | now | the maintainer's time | the maintainer's Mac |
| SS-0B The Windows bytes, second reader | S | opus xhigh | done 2026-12-26 | | none |
| SS-0C The bytes with the chip, second reader | S | opus xhigh | done 2026-12-27 | | none |
| SS-0D The chip on real PCs, a script | M | opus medium, the maintainer | now | two PCs with a TPM 2.0 (one is the least), the maintainer's time | those PCs |
| SS-1 Settings file | M | opus medium | now | | box |
| SS-2 Settings save | M | opus low | SS-1 | | box, GitHub Windows |
| SS-3 Folders, Windows and Linux | M | opus low | now | claude4's word | box, GitHub Windows |
| SS-4 Folders, Apple | S | opus low | SS-3 | claude1's word | box, Mac day |
| SS-5 Rust half and engine | L | opus medium, review xhigh | SS-0 | | box |
| SS-6 Android half | L | opus medium | SS-5 | Gradle on the maintainer's Mac | that Mac |
| SS-7 Linux half | L | opus medium | SS-5 | | box |
| SS-8 Windows half, basic | L | opus medium | SS-7 (the crate), SS-0B | **the maintainer's yes to kind `01`** | box, GitHub Windows |
| SS-8B Windows half, the chip | L | opus medium, review xhigh | SS-8, SS-0D | **the maintainer's yes to kind `02`** | box, GitHub Windows |
| SS-8C The chip on a real PC and a virtual one | M | opus medium | SS-8B | the PC, **the maintainer's word on a virtual machine**, the maintainer's time | that PC, the virtual machine |
| SS-9 Apple half | L | opus medium, erase code review xhigh | SS-5 | | box, Mac day |
| SS-10 SDK | M | opus medium | now; its row after SS-9 | claude2's word | box, Mac day |
| SS-11 Publishing | M | sonnet medium | SS-6 to SS-9 | | box, that Mac |
| SS-12 Gallery | M | opus low | SS-2, SS-6 to SS-9 | | box, Mac day, that Mac |
| SS-13 Twins | M | opus low | SS-6, SS-9 | | that Mac, Mac day |
| SS-14 Direct calls, desktop | M | opus medium | SS-7, SS-8 | | box, GitHub Windows |
| SS-15 The Mac day | M | opus medium | SS-4, SS-9, SS-10, SS-12, SS-13 | the maintainer's yes to the rental | rented Mac |
| SS-16 iPhones | M | opus medium | SS-15 | the maintainer's yes to the runs | Test Lab |
| SS-16B Android on emulators, and Test Lab | S | opus low | SS-6 | the emulators on the maintainer's Mac, **the maintainer's yes to the Test Lab run** | that Mac, Test Lab |
| SS-17 The phone | M | opus medium | SS-12, SS-13 | the phone is free | the phone |
| SS-18 Security review | M | opus xhigh | SS-5 to SS-10, SS-8B, SS-8C, SS-14 to SS-16 | | none |
| SS-19 Guide and records | M | sonnet medium, opus low | all | | none |

**Rounds, at most four agents each:**

1. SS-0, SS-0B and SS-0C (all done), SS-1, SS-3. SS-0A and SS-0D when the maintainer has time.
2. SS-5, SS-2, SS-4, SS-10 (without its row).
3. SS-6, SS-7, SS-9. They share no file: Kotlin, the desktop crate, the Apple crate.
4. SS-8, SS-13, then SS-12 and SS-11.
5. SS-8B and SS-14 beside SS-15, then SS-8C, SS-16 and SS-17. SS-8B touches the desktop crate alone; SS-11 and SS-12 take the basic half first and need one more line each when the chip is in.
6. SS-18, its fixes, SS-19.

**Twenty-seven tasks:** 6 S, 15 M, 6 L; SS-16B was added after the review of SS-6; the decision of 2026-12-27 added SS-0C, SS-0D, SS-8B and SS-8C, and the second reader's points made SS-0D an M. SS-8B is the largest task of the plan; if its review finds it too much for one, the split is "is there a chip, and the state table" first and "the file and the example" second. SS-7 and SS-8 grew by the review's tests and stay L; SS-9 lost the login keychain. The E7 plan had 11 tasks for Android alone.

**Other lanes.** The plans for notifications and for pictures on Linux and Windows touch the same shared files (root `Cargo.toml`, `fuzz/`, the galleries, `halves.rs`, the twins, `AGENTS.md`). The coordinator is their one writer, and one task at a time is in a gallery or in `fuzz/`.

## Edits for the coordinator

1. The root `Cargo.toml`: four members, each with its skeleton. `Cargo.lock` gains only their own entries.
2. The `windows` features `Win32_Security_Cryptography` (DPAPI, `BCryptHash`, and all of the chip's calls), `Win32_System_TpmBaseServices` (SS-8B; types and constants only) and `Win32_UI_Shell` for the crates that call them. The task reads which other features their types need.
3. `docs/README.md` rows for the design and this plan (the file has another session's changes, so it was not edited).
4. The release plan: the published set gains `framebind-settings`, `framebind-plugin-secure-store`, `-apple`, `-desktop` and `dev.framebind:plugin-secure-store`; exit test X gains an outside app with both.
5. The images lane: the encrypted picture cache of [D-SCOPE-29](../decisions.md#d-scope-29) (4) keeps its key in this store, has to name a strength, and treats the key it reads on Windows and Linux as untrusted.
6. The first-party app: with `app_only()` it keeps nothing on Windows and Linux. What the vault does there is its own decision, with [D-SEC-06](../decisions.md#d-sec-06).
7. `AGENTS.md`, guideline 22: the secure store's Rust half uses text too, for `unwind::drop_panic_payload`, as the demo's, the Live Updates plugin's and the notifications plugin's do.

## Open after 0.1.0 unless someone provides it

- The strong keychain on a Mac with a real profile, if SS-0A fails; a notarised app with a paid account in any case.
- A locked iPhone, a real uninstall and reinstall on an iPhone, "Offload App", a restore from a backup.
- A Windows PC with a roaming profile, a domain, and automatic sign-in.
- A new mainboard, a firmware update of the chip, a new processor; a cleared chip and a cloned disk, if no virtual machine is allowed; Windows 10 and Windows on Arm, unless one of SS-8C's machines is one.
- oo7 as the keyring.

## Execution notes

- **SS-12, the cards (2026-12-28).** Two cards on the gallery's Plugins page, with the halves in the desktop, Android and Apple galleries. On a Mac the secure store card says that the app is not signed for it, and the App settings card keeps nothing on Apple's systems, whose host gives an app no folders. The secure store card keeps one short made-up value, shows it in a masked field and only when it is its own, and asks nothing before a press, since a question can start a Linux user's keyring. The App settings card keeps the theme choice and no counter; a start on a lab screen neither reads nor writes it. **A lab value with no `open=`, as `compare.sh` sets for every other scenario, does not reach the gallery, so there the kept theme shows.** Left out of E7-6: 16 KiB, the length and the sum, "Run 10" with its times, and the pinned heap count. **SS-13 and SS-17 compare those: the 16 KiB with its length and sum, "Run 10" and the counter come to the cards with SS-13.**
- **2026-12-26, the design review** (opus xhigh, 11 Important). All points are in the design and in the tasks above. Two things were found on the way: Apple's keychain deletes an item it cannot decode, and KeePassXC gives a prompt object for every new item, so a put that refused every prompt would never store anything there.
- **2026-12-26, the maintainer's answers:** "yes to all", as recommended (the design's section 12). The bytes of the Windows file are shown separately.
- **2026-12-27, SS-1 and SS-2** (`crates/framebind-settings`), where the build differs from the E7 plan:
  - **A thread of its own saves, not core's `spawn`.** `spawn` works only on the UI thread inside the runtime, core has no public way to ask for that, and the end of the app drops the jobs that wait there. The thread `framebind-settings` (at most one for each file, ended when nothing is left to save or its last try failed) works from any thread, so a worker's change is saved too and needs no `flush`. The tests about a full `spawn` queue and a worker's change that queues nothing are replaced by `a_refused_thread_leaves_the_change` and `a_worker_change_is_saved_too`.
  - **New errors:** `BadName`, `NotFinite` and `FolderRefused`. A name that Windows keeps for a device is refused on every platform.
  - **`open_empty` and `open_empty_in`** are the app's way to start again after a refused file.
  - **A file of no bytes is `Corrupt`.** The file with a marker, a version and no entry opens empty.
  - **The review's fix round, the same day.** The file starts with the marker `46 42 53` before the version, so a damaged file is not taken for a newer one's; the version is judged before the size, and `TooLarge` is only for a text that a caller sets. A second open of a file in one process shares the first one's state. Temporary names have a random part. A failed save is tried twice more. `flush` never writes itself: it starts the saver and waits.
  - `clear` answers nothing, since it cannot fail.
- **2026-12-27, the maintainer's decision on Windows:** the developer chooses between basic protection and basic plus the PC's security chip, both in 0.1.0; Windows Hello is proposed for right after it, with biometrics on phones and Macs. SS-8 was split: SS-8 keeps the basic way as it was, SS-8B is the chip, SS-8C the session on a real PC, SS-0C the second reading of the new bytes, SS-0D a try before anything is built. The earlier reason to wait, a missing cipher crate, was wrong: Windows' CNG has AES-GCM, and the `windows` feature for DPAPI brings it. New in the API: `NoHardware` and `KeyHolder::Tpm`.
- **2026-12-27, the second reader of the bytes with the chip (SS-0C):** both examples rebuilt, every byte equal, no critical point. Its points are in the design (section 11.2) and in SS-0D, SS-5, SS-8, SS-8B and SS-8C. The largest: "not ready" is not "no chip"; a key is dead only by a code that was seen on a machine; an unknown version or kind is `UnknownVersion` and the file is kept; the example in the docs has an arm for a cleared chip. `Win32_System_TpmBaseServices` is allowed; its function is looked up at run time.
- **2026-12-27, the desk checks (SS-0):** done, reads only and two `cargo clippy` runs on the box (6 s each). Three texts would have led the builder of SS-5 astray: the example made its stores on a worker thread, which panics; `NoHardware` could be read out of `security`, which says `NotMade` or `Unknown` on a PC with a good chip; `unlock` had no switches, so it could not know whether to make the chip's key. All three are settled in the design (sections 5.1, 5.8 and 5.9). One of the approved Android answers needs another way than planned: the Keystore does not refuse our key before the first unlock.
- **2026-12-27, SS-5 and its review:** built (`plugins/secure-store/rust`), reviewed at `xhigh` (no Critical, 8 Important, 8 Minor) and fixed in one round; the design's section 11.4 has what changed. New duties of the halves are in SS-6 to SS-9 under "From the review of the Rust half". Fuzzed 8 processes for 120 s on each target, no finding; the 600 s of the task were not run.
- **2026-12-27, SS-9, built** (`plugins/secure-store/apple`); its review is open. Where it differs from the design is in the design's section 11.5; two of the points would have broken the store: a delete with `kSecMatchLimit` is refused on an iPhone, so no first run would have ended, and on a Mac an app with no access hears "not found" from a search, so a `get` would have said `None`.
  - **On the rented Mac** (macOS 26.6.2): the crate's tests as a Mac program and as a Catalyst one. An ad-hoc signed app hears `NotSigned` from every call, with an app group too; with `keychain-access-groups` and no profile macOS does not start it. The login keychain held nothing of ours. The Mac and Catalyst libraries hold no symbol of `first_run`.
  - **In the simulator of iOS 26.5,** with a made-up access group linked into the test program: five ignored tests pass over the real keychain, each call, the class after an update, the refused limit, and the first-run rule over a real folder. A simulator is no device: SS-15 and SS-16 stay as they are, and these five tests can run there in a signed program.
  - **The review's fix round, the same day,** is in the design's section 11.6: one point would have erased a Mac app's secrets at the first start of its iPhone app on the same Mac. The half runs in a real app in a simulator with `plugins/secure-store/apple/tests/simulator/run.sh`.
  - **What is left for real devices** is the table in the crate's README, "What only a real device shows", with where each row can run. For SS-15 the rows of a signed Mac app, the iPhone app beside its Mac build among them; for SS-16 the rows of Test Lab; the rest needs a person with a phone (SS-17's session is Android's, so it is not planned in any task).
- **2026-12-27, SS-7, built** (`plugins/secure-store/desktop`). Where it differs from the design is in the design's section 11.7. Every test runs over a fake keyring on a private `dbus-daemon`, which behaves as GNOME Keyring, KWallet or KeePassXC do by their sources; `check_half` passes over all three kinds. The real programs ran later the same day, in a container (below).
  - **`check_half` was mended** (`platform/testing/checks.rs`): one check dropped the fake system before it asked the half, and a fake on a bus ends with it.
  - **`framebind-portal` gained `connect_without_portal`.** `connect` tells the portal the app's id and starts a portal that does not run.
  - **For SS-8:** `src/half.rs` takes the engine and a closure for the close. Windows gets a keeper beside `service/` and a line in `half.rs`; `AppId` is checked and in lower case already, and Windows' reserved names (section 6.2) are not looked at.
  - **The review's fix round, the same day** (no Critical, 8 Important, 10 Minor), is in the design's section 11.8. The fakes were made as unkind as the programs first.
  - **The run with the real programs** (2026-12-28, in a Debian 13 of its own): GNOME Keyring 48.0 passed its 5 scenarios, KWallet 6.13.0 its 4, KeePassXC 2.7.10 its 3, and two programs at once their 2, each over `dbus-daemon` 1.16.2 and `dbus-broker` 37. **The 6 scenarios with a person at a window have not run.** KeePassXC needs Debian's `keepassxc-full` (the minimal one has no Secret Service) and gets its database over its own D-Bus interface, since it crashes by itself with `--pw-stdin`. **It does not take a secret that holds one of its references;** the design's section 11.8 has what it refuses and why the store's form stays. The tools: `plugins/secure-store/desktop/tests/real-keyrings/` (`Containerfile`, `run.sh`, `scenarios.sh`), and the ignored test `a_real_keyring_does_as_told`, which takes its steps from `FRAMEBIND_REAL_KEYRING`. It needs a program that runs containers. 337 packages beyond Debian 13's base image, 185 MB to load, 712 MB on disk; without the screen for the steps by hand 276 packages, 146 MB, 592 MB. Each scenario has an empty home folder and runs twice, over `dbus-daemon` and `dbus-broker`:

    | | What it has to show | A person at a window |
    | --- | --- | --- |
    | each program alone | put, get, restart, get; bytes 0 to 255 unchanged, and a secret that contains `{REF:...}` but with KeePassXC; delete; two processes that put one new name at once leave one item | no |
    | GNOME Keyring | `session` is in `Collections`; a lock during a loop of gets gives the secret or `Locked`, never `None`; a damaged and a missing `login.keyring` are `Locked` | no |
    | | a new user's first start; a prompt that is closed is `Refused`, and a second `unlock` opens | **yes** |
    | KWallet | a wallet opened at sign-in is `Locked` until `unlock`, which shows nothing; what the attributes file holds; a write and a delete as the wallet closes are no false success; a kill within 5 s of a put loses at most that put | no |
    | KeePassXC | a slow or refused save; a secret that holds a reference is `Refused` and the old one stays | no |
    | | two locked databases, one window after the other; a tab that is closed during a loop; as installed, "allow once" and then "deny"; the recycle bin off and a late "yes" to a deletion, which leaves the newer secret | **yes** |
    | two at once, in both orders | which one answers after both have run | no |
- **2026-12-27, SS-6, built** (`plugins/secure-store/android`); its review is open, and so is its run on a phone (SS-17). Where it differs from the design is in the design's section 11.9.
  - **The review's fix round, the same day** (no Critical, 4 Important, 6 Minor), is in the design's section 11.10. What only a device shows is the table of SS-16B, and SS-17. The table's test app ran in Test Lab on 2026-12-27, on two virtual phones and a Pixel 8 (`one-run`); the script's other rows have not run.
- **2026-12-27, SS-8, built** (`plugins/secure-store/desktop`: `src/blob/`, `src/blob_files/`, `src/blob_keeper/`, `src/win32/`); its three runs on Windows are in the design's section 11.12. The review found no fault in the format, and that the clean-up could take away a secret that was just stored; the fix is in the same section. Where it differs from the design is in the design's section 11.11.
  - **The runs' tools** are in the public test repository, commit `6ac66bc`: `tools/store-tests.sh`, `store-users.ps1`, `store-chip.ps1`, `store-folder.ps1`, and the workflow `secure-store.yml`.
  - **For SS-8B:** `blob::Kind` gains `Chip` with a module `blob/chip.rs` beside `basic.rs`, `kept_in` and `check_kind` in `blob_keeper` then say `Hardware`, and `has_hardware`, `security` and `unlock` there get their chip parts. The file `chip.lock` in the folder is already left alone by `clear` and `count`.
- **2026-12-27, SS-3, built and reviewed** (`framebind-host/src/app_folders/`, `framebind-linux/src/run/folders/`, `framebind-windows/src/start/known_folder.rs`). On Windows Server 2022, Server 2025 and a Windows 11 on Arm (2026-12-28): the folder is the local one, an id that starts with `com1` gets a real one, its access list names neither everyone nor the PC's users, `Settings::open` works, and a `clear` of the secure store leaves the settings in the same app folder.
  - **Beyond the design as it stood:** on Linux the files have a folder of their own beside the program's `assets`; three folders that are not apart, a folder that everyone can write, and a user's home while the program runs as root give no folders.
  - **`framebind-core` gained `HostValues::folders`,** so that the host sees the folders that the app's own code named.
