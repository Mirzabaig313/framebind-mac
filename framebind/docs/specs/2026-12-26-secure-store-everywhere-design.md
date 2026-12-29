# Secure storage and app settings on all five platforms (design)

**Status:** written on 2026-12-26, corrected on 2026-12-26 after the design review, changed on 2026-12-27 by the maintainer's decision on Windows (section 11.1) and, the same day, by the second reader of the bytes with the chip (section 11.2) and by the desk checks of task SS-0 (section 11.3). What building each half changed is in sections 11.4 to 11.12. Built, but for the protection with the security chip and the folders on Apple's systems. The plan is [`../plans/2026-12-26-secure-store-everywhere.md`](../plans/2026-12-26-secure-store-everywhere.md). It covers Android, the iPhone, the Mac, Windows and Linux for 0.1.0 ([D-OSS-21](../decisions.md#d-oss-21)), and builds on [`../plans/2026-12-15-essentials-storage.md`](../plans/2026-12-15-essentials-storage.md) ("the E7 plan"), whose Android crypto design the maintainer approved on 2026-12-15 (its questions 1 to 6, 7, 11 and 14). The maintainer answered its questions on 2026-12-26 (section 12). The bytes of the Windows file are approved for the basic protection (section 6.2) and for the protection with the security chip (section 6.3).

**How to read a claim.** `[n]` points to a source in section 13, read on 2026-12-26, or on 2026-12-27 from number 44 on. "Unverified" means that no source was read or that the source does not say it. A cell of a table in section 3.6, 5.7, 5.8 or 8 with no number is general knowledge and counts as unverified too. The plan's task for that platform checks what it can.

## 1. What it is, and what it cannot be

Two parts:

- **`framebind-settings`**, a plain Rust crate for small settings (a switch, a counter, a theme). The file is plaintext on every platform. Never a secret in it.
- **`framebind-plugin-secure-store`**, a plugin that keeps small secrets (a token, a wrapped key) by name. Each platform's half uses that platform's own store.

The platforms do not protect a secret equally, and no code of ours changes that:

| Platform | Store | Can another program of the same user read or replace the secret? |
| --- | --- | --- |
| Android | our encrypted file, its key in the Keystore | no |
| iPhone | the Keychain | no |
| Mac, signed with a provisioning profile | the data protection keychain | no |
| Mac, signed ad hoc | none: every call answers `NotSigned` | |
| Windows, basic | our file, encrypted by DPAPI | **yes, silently** |
| Windows, basic plus the security chip | our file, encrypted by DPAPI and under a key in the PC's TPM | **yes, silently.** The chip stops a copy of the disk, not a program |
| Linux | the Secret Service (GNOME Keyring, KWallet and others) | **yes, silently, while the keyring is unlocked** |

So an app names the strength it accepts when it opens the store, and is refused where the platform gives less. Such an app stores nothing there. A vault can then ask for its password at each start instead.

## 2. Apple

### 2.1 Which keychain

macOS has two keychains behind one API, `SecItem` [1]. The iPhone and Mac Catalyst have the data protection keychain only [1]. **0.1.0 uses the data protection keychain alone, on every Apple system.**

| | Data protection keychain | Login keychain (file-based) |
| --- | --- | --- |
| Who can read an item | apps in its access group, which comes from the code signature [1][2] | an access list on each item; the system asks the user about another program [1][9] |
| What the app needs | an entitlement: "These entitlements must be authorized by a provisioning profile" [1] | nothing |
| Without it | error -34018, `errSecMissingEntitlement` ([3], `SecBase.h:341`; [8]) | works |
| Accessibility classes (section 2.3) | yes | no ([3], `SecItem.h:185`) |
| Future | Apple's default advice [1] | "on the road to deprecation" [1] |

**The entitlement.** Either `keychain-access-groups` or the app's own id, `com.apple.application-identifier` on the Mac [2]. The first is a restricted entitlement: a Mac app claims it only with a profile at `Contents/embedded.provisionprofile` [4]. `com.apple.security.application-groups` needs no profile [4], but it is no way round: Apple's support engineer writes that app groups cannot be keychain access groups on macOS [8].

**What follows for `framebind run mac`.** The tool signs ad hoc by default, with no team and no profile (`crates/framebind-cli/src/apple/signing.rs`). So on a developer's first run every call answers `NotSigned`, whose text says what is missing. The tool takes `--profile` for an iPhone build only; `framebind build mac --sign <identity> --profile <file>` is new (question 1).

**Can a free Apple account make such a profile?** Apple's table of Mac capabilities has "Keychain sharing" in all three columns, the free one ("Apple Developer") included [5]. Members of that column "can't distribute apps" [5], and a profile of a free account lasts 7 days [8]. So a free account should be enough to develop and test, and the paid programme is needed to give the app away. The plan's task SS-0A tries it before anything is built on it. Apple has published nothing newer on it (checked on 2026-12-27): the last change of TN3137, of 2026-09-24, is about backups of the file-based keychain, and the last one of TN3125 is of 2024 [1][4]. That a Mac app signed for development works with a free account's profile stays unverified until SS-0A.

**Signing alone is not enough.** A program of the same user could start the app with a library of its own, or attach to it. The hardened runtime is Apple's protection against that [35]. A Mac build with a profile therefore always has it. In a release build the tool refuses `com.apple.security.get-task-allow` and the runtime's exceptions `com.apple.security.cs.*`, which open it again; in a debug build it names them in one line.

**The login keychain is not in 0.1.0** (decided, Q1). What is known, for whoever takes it up:

- An ad-hoc signature is tied to one build, so macOS asks again after each rebuild [9].
- The access list belongs to one item, so a single "unlock" does not cover the others.
- No query option stops the question: "Legacy keychain items will still activate UI if needed" ([3], `SecItem.h:1019`). `SecKeychainSetUserInteractionAllowed(false)` works for the whole process and is deprecated since macOS 10.10 ([3], `SecKeychain.h:639`). Whether it also stops the window of a locked keychain is unverified.
- Without the hardened runtime, another program can act as the app, so "asks the user" would promise too much.
- Since macOS 26.4 a keychain file "might not be a standalone item": parts are kept in `/var/db/SystemKeys`, without which a backup of the file "might be useless" [1].

### 2.2 The items

One generic password item per secret, through `SecItemAdd`, `SecItemCopyMatching`, `SecItemUpdate` and `SecItemDelete`: a C API, so Rust calls it with no Swift. The functions and constants are declared by hand with their header lines; `objc2-core-foundation` is in the lock file. The app links `Security`, named in `[package.metadata.framebind.apple]`.

| Attribute | Value | Why |
| --- | --- | --- |
| `kSecAttrService` | `<bundle id>.framebind.secure_store` | two apps of one team can share an access group, and a query with no group matches every group of the app [2]; the bundle id keeps them apart |
| `kSecAttrAccount` | the name | the keychain encrypts metadata under a key of its own [6] |
| `kSecUseDataProtectionKeychain` | true, always | Apple: "highly recommended" for all operations [10] |
| `kSecAttrSynchronizable` | false, always | no iCloud Keychain |
| `kSecAttrAccessible` | section 2.3, **written by an update too** | an item made by an earlier version with another class gets today's |
| `kSecMatchLimit` | one or all, in a search; **never in a delete or an update** (corrected on 2026-12-27) | an iPhone's keychain takes match keys from `SecItemCopyMatching` alone and refuses a delete that has one [79]. A delete takes every match by itself ([3], `SecItem.h:1261`), so `clear` still means every item of the service |
| `kSecAttrAccessGroup` | not set: the app's default group | sharing with an app extension is not in 0.1.0 |

A put updates first and adds when no item is there. If the add finds that another process added it meanwhile (`errSecDuplicateItem`), it updates once more.

**No cipher of ours.** The keychain encrypts items with AES-256-GCM, and reading a secret "always requires a round trip through the Secure Enclave" [6]. That this holds for the data protection keychain of an Apple silicon Mac is read from the page and not tested.

**`None` does not mean "never stored".** Two ways a stored secret comes back as "not found":

- **A damaged item.** Apple's keychain treats an item it cannot decode as absent ("This item was never here, keep going") and deletes it afterwards [38]. No error reaches the app. The same lines are in the source Apple published for macOS 26.5. No source of macOS 27 was found, and the release notes that were read do not name the keychain [69].
- **A move to a new iPhone.** Items for this device only stay behind [11], while the app's files arrive with the backup.

So the crate's docs say, and the guide repeats: *an app that has data which needs the key treats `None` as a lost key, never as a first start.* On Apple systems `Corrupt` and `KeyLost` do not occur.

**The Secure Enclave as a key of ours: not in 0.1.0.** It holds P-256 keys only [7]. We would encrypt under such a key and store our own blob, for a protection the keychain already gives. It becomes useful with biometrics (section 10).

### 2.3 When an item can be read

| Class | Readable | On a restore to another device |
| --- | --- | --- |
| `WhenPasscodeSetThisDeviceOnly` | unlocked, and only with a passcode; the items are deleted when the passcode is removed [11] | gone |
| **`WhenUnlockedThisDeviceOnly`** (decided, Q5) | unlocked [11] | gone [11] |
| `AfterFirstUnlockThisDeviceOnly` | from the first unlock until a restart, so also on a locked phone [11] | gone |

The choice is Apple's own recommendation for an app that needs its items in the foreground ([3], `SecItem.h:588`). An app on Framebind draws nothing in the background, and work while the app is closed is not in 0.1.0 ([D-SCOPE-28](../decisions.md#d-scope-28)). On a locked phone a call answers `Locked` (question 5).

**On a Mac "unlocked" probably means "signed in".** Apple's page on the file classes says that Apple silicon Macs use a boundary around logging in and out, not around locking [12]. For keychain items this is unverified.

### 2.4 Uninstall and reinstall on an iPhone

**Section 11.6 changed parts of this one** (no rule for an iPhone app on a Mac, a look for the marker before each put, a third sync, the note).

On an iPhone, keychain items stay after the app is deleted. Apple does not document this and calls it an implementation detail; the forum thread has reports up to iOS 17.5 [13]. Nothing newer from Apple was found on 2026-12-27: the release notes of iOS 26.4, 27 and 27.2 do not name the keychain [69]. Developers still report in 2026 that the items stay [70]. The rule below is right in both cases: if iOS deletes the items one day, it finds nothing to erase. On Android the same secrets go. So a new install on an iPhone could find the secrets of an old one, perhaps another person's.

**The rule: a new install starts empty** (question 6). An iPhone's app folder goes with the app, so a file there tells a new install from an old one. The half's first call, before anything else:

1. Opens the marker `secure-store-installed` in the app's Application Support folder. If it is there, the half syncs it and its folder once in each run before the first put, and the rule is done.
2. If the open says "not found", and only then, makes the folder if it is missing, then creates `secure-store-pending`. **A pending file that is already there counts as success:** an earlier run died here. Any other failure (a locked phone, a full disk) answers an error, and nothing is erased.
3. Deletes every item of its service. "Nothing found" counts as success. **After any other failure no marker is written**, and the call answers the error; the next call starts at step 1.
4. Renames the pending file to the marker, then syncs the marker and its folder. Only after that sync does a put run. So no crash or power cut can lose the marker and keep a new secret, which the next start would erase.

One lock covers steps 1 to 4, and step 1 is read inside it. `unlock` waits for it too.

The marker is part of the phone's backup, so a restore on the same phone keeps its secrets. **"Offload App" keeps an app's documents and data** [39], so the marker stays and nothing is erased; whether that holds for this file is checked by hand when someone can. The half asks no file times or sizes, since `stat` is on Apple's required-reason list (`scripts/build-apple.sh`).

**The rule is compiled for the iPhone only.** On the Mac and in Catalyst the code is not there: deleting an app leaves its keychain items and its folder, and a reinstall finds both.

**An app extension is refused by code.** It has a folder of its own, so it would erase the app's secrets. The half looks once whether its bundle is an extension (the bundle's path ends in `.appex`, or its `Info.plist` has `NSExtension`) and then answers every call `Unavailable`, before the rule runs.

Between uninstall and reinstall the items are still in the phone's keychain, where the app's team alone can read them.

### 2.5 The simulator

The simulator's files belong to the Mac's user, so other programs of that user can reach them. `security()` therefore says `AnyProgramOfTheUser` and `Unknown` there, not `ThisApp`. A store opened with `app_only()` still works in a simulator build, and only there: this is decided when the app is compiled for the simulator, such a build runs on no phone, and without it a vault could not be tried in the simulator. `in_hardware()` is refused there. The docs say: test secrets only.

## 3. Windows

### 3.1 The ways

| Way | Who else can read | Size | Verdict |
| --- | --- | --- | --- |
| **DPAPI**, `CryptProtectData` for the user | any program of the same user: "only a user with the same logon credential" is the whole check [14]; Microsoft calls it "a small drawback ... that all applications running under the same user can access any protected data that they know about" [19]; Google says the same of Chrome's cookies [15] | no limit is documented | **chosen** |
| Credential Manager, `CredWriteW` | the same: a generic credential is "visible to other logon sessions of this same user" [16] | 2,560 bytes [16], under our 16 KiB | rejected: too small, no better |
| **DPAPI plus a key in the TPM** (CNG's Platform Crypto Provider) | the same programs. The key cannot be taken out of the chip [17], but another program of the user can use it by its name, as Microsoft's sample tool does [46] | our own file (section 6.3) | **chosen on 2026-12-27** as the second protection, for a developer who asks for it |
| Keys isolated by virtualisation (`NCRYPT_REQUIRE_VBS_FLAG`) | not found | | rejected for now: Microsoft marks the information as prerelease [18] |

**Two protections, and the developer names one** (the maintainer, 2026-12-27; both in 0.1.0). The TPM is the PC's security chip: a separate chip, or a part of the processor, that makes keys and uses them without giving them out.

- **Basic:** DPAPI alone, `SecureStore::any_strength()`.
- **Basic plus the security chip:** DPAPI and a key in the TPM, `SecureStore::any_strength().in_hardware()`. Without a chip that call is refused; it never falls back by itself.

**What the chip adds.** DPAPI's master keys are protected by the user's password and lie in the user's profile [19]. So someone with a copy of the disk and the password can decrypt the data. With the chip, that person needs the PC itself too. **It does not stop a program in the user's session** (section 3.6). Its cost: secrets are lost when the chip is cleared or replaced, each call is slower, and making the key takes seconds.

**No new package.** The design of 2026-12-26 held the chip back because no cipher crate is in the lock file. None is needed: Windows' own CNG has AES-256-GCM (`BCryptEncrypt`, `BCryptDecrypt` [48]), and the chip's provider has RSA (`NCryptEncrypt`, `NCryptDecrypt` [44][46]). Both are in the `windows` crate we have, under the feature `Win32_Security_Cryptography` that DPAPI needs already (read in version 0.62.2).

### 3.2 What the entropy value does

DPAPI takes "additional entropy" that must be the same when decrypting [14]. We give it the app's id, the secret's name and the format version (section 6.2). It stops a mix-up: a file renamed to another name, or taken from another app, does not open. **It is not a secret.** It can be worked out from public facts, so it does not stop a program that wants to read our data. Hiding a value in the program or a file would not either: Microsoft says the same of an entropy that is "simply saved to a file" [19].

### 3.3 Passwords, domains, roaming, packages

- **A changed password** (by the user, who knows the old one): data stays readable, as seen on a local account (section 11.12). "When a user's password is changed, all MasterKeys are re-encrypted under the new password" [19].
- **A reset password.** What Microsoft writes depends on the account:

  | Account | What Microsoft says | For our files |
  | --- | --- | --- |
  | local | master keys can be left that cannot be decrypted: "One way that this can happen is when the password of a local user has been administratively reset" [20]. A Microsoft developer wrote in 2004 that this is by design and lasts until the old password is set again [71] | **seen on 2026-12-27** (section 11.12): not readable, 0x8009000B; with the old password set again they open; a new secret works at once |
  | in a domain | after a reset by an administrator or "from another device" the new password does not open the data, and the domain's backup keys do [72] | readable once the PC reaches a domain controller |
  | **a Microsoft account** | **nothing was found,** neither for a password changed on the web nor for a sign-in by PIN | unverified. The test: a PC with such an account, a stored secret, the password reset on the web, a new sign-in, a read. GitHub's Windows machines cannot do it |

  The page of `CryptUnprotectData` names no code for this case [32]. The post of 2004 says that `NTE_BAD_KEY_STATE` (0x8009000B) "is returned when the master key can't be decrypted" [71]; it speaks of the older key containers, which rest on DPAPI. For our files it is the code too, on a local account (section 11.12).
- **In a domain** the domain controller holds a backup key that can recover every user's master keys [19]. So an administrator of the domain can decrypt what the app stored. A PC that has never reached a domain controller can fail to make its first master key, with error 0x80090345, until it reaches one [31].
- **DPAPI's own prompt is on its way out.** Microsoft removes the way through a prompt structure in April 2027, and data protected through it will not open then [32]. We pass none, so our files are not touched.
- **An empty password, or one that Windows keeps for automatic sign-in,** protects a copy of the disk badly or not at all.
- **The half never deletes a file it cannot open.** The old password or a restored profile can bring the key back.
- **Roaming.** DPAPI data can be decrypted on another PC with a roaming profile [14]. Our files are in the local folder [21], so the files stay.
- **Packaged (MSIX) apps.** A packaged full-trust app's new files under `AppData` go to a private place and are removed with the app [22]. That is tidiness and no protection. MSIX is not in 0.1.0 ([D-OSS-22](../decisions.md#d-oss-22)).
- **An unpackaged app's files stay after its folder is deleted.** There is no uninstaller in 0.1.0.

### 3.4 The chip: the construction

**What is done.** For each write the half makes a fresh AES-256 key `K` and a fresh 12-byte nonce, and encrypts the secret with AES-256-GCM. It wraps `K`, which means that it encrypts this key with another one: RSA-OAEP, under the app's RSA key in the chip. The wrapped key, the nonce and the ciphertext then go through DPAPI, which is the outer layer. To read, the user's DPAPI has to open the outside **and** this PC's chip has to unwrap `K`. Section 6.3 has the bytes.

| Way | For | Against |
| --- | --- | --- |
| **A fresh AES-256-GCM key for each write, wrapped with RSA-OAEP** | Two standard parts, used as documented: Microsoft's sample for a hardware key has the same OAEP with SHA-256 and no label, and says it "suits small inputs, such as a cryptographic key" [47]. In a study of TPM 2.0 chips every firmware whose list was read has RSA, OAEP and SHA-256 [53] | the RSA key takes seconds to make; one chip operation for each read; about 270 more bytes in a file |
| An ECDH key in the chip | made fast | a second key pair for each write and a key derivation, put together by us; the provider's own list of functions has neither `NCryptSecretAgreement` nor `NCryptDeriveKey` [46] |
| One data key for the app, or one for each secret, wrapped once | fewer chip operations | one more file whose loss loses everything; nonces have to stay unique over years; the data key stays in memory |
| A random value, wrapped by the chip, as DPAPI's entropy | no cipher call of ours at all | the chip's part would rest on how DPAPI mixes the entropy in, which Microsoft describes only in an article of 2001 [19] |
| An AES key in the chip | the shortest | not in the provider's documentation [17][46] |

**Why the first:** it is the simplest one in which each of the two locks holds by itself with a documented, standard part. A key used for one message needs no nonce bookkeeping.

**Why DPAPI is outside:**

- The secret reaches DPAPI only as ciphertext.
- DPAPI finds most damage first, so the slow chip is not asked about a damaged file.
- GCM's tag, checked last, finds output that DPAPI may have damaged [32]. So this kind needs no digest.

**What is authenticated.** The version, the kind, the app's id and the name are in DPAPI's entropy and in GCM's associated data. A file moved to another name, taken from another app or marked as the other kind does not open.

**What it does not prove.** Anyone who has the public part of the key can wrap a `K` of their own, and that part lies in the user's profile. So a file of this kind can be forged by a program of the user, or by someone who has the disk and the password. The chip keeps secrets from being **read**; it does not show who **wrote** them. Section 8.2 holds for both kinds.

**RSA with 2048 bits** is the size that TPM 2.0 chips share; the provider's own documentation has 2048 as its largest [46], one of the newest chips has no 3072 [53], and Microsoft's newer provider for its Pluton chip offers 2048 alone [47]. A longer key or another algorithm would be a new kind. There is no step down to SHA-1: a chip that refuses SHA-256 does not count as a chip here (section 3.5).

### 3.5 The key in the chip

**Is there a chip?** Windows' own service for the TPM is asked first, through `Tbsi_GetDeviceInfo` [64]. `NoHardware` is the answer only when it is certain:

| What is seen | `put` and `get` with `in_hardware()` |
| --- | --- |
| the service says 0x8028400F, "cannot be found on this computer" [64] | `NoHardware` |
| the service names a version other than 2.0, so also TPM 1.2 | `NoHardware` |
| the provider's `PCP_TPM_IFX_RSA_KEYGEN_VULNERABILITY` is not 0 | `NoHardware` |
| making the key answers 0x8029041F, "blocked on this TPM due to known security vulnerabilities" [65] | `NoHardware` (a put or `unlock` only) |
| a key just made refuses OAEP with SHA-256 (below) | the key just made is deleted, `NoHardware` (a put or `unlock` only) |
| **anything else:** the service does not answer or says "version unknown", a property cannot be read, 0x80090030 | **`Unavailable`** |

0x80090030 says "not ready for use" [65], which a chip can be after a start. If it counted as "no chip", an app would fall back to the basic way on a PC that has one. A store of `any_strength()` does not ask this table: it tries to open what it finds, and answers `Unavailable` when the chip is not there.

**Weak Infineon chips.** Some Infineon firmware makes RSA keys that can be worked out from their public part (ROCA, CVE-2017-15361) [67]. Windows stops such a chip from making RSA keys, but the chip's own root key, which protects ours on the disk, can still be a weak one [67]. So the property is asked before a key is made, and not only the error 0x8029041F.

**The key:**

| | |
| --- | --- |
| Provider | "Microsoft Platform Crypto Provider", a constant. The software provider is used by tests only |
| Name | `framebind.secure_store.` and the SHA-256 of `A` (section 6.2) in small hex digits: 87 characters. A fixed length, since Microsoft's software provider limits a key's name to `MAX_PATH` characters [57] and an app's id can have 247. **This name belongs to kind `02` alone** (RSA, 2048 bits, OAEP with SHA-256). A later kind with another key takes another name, so a version that knows only kind `02` never judges, replaces or deletes that key |
| Scope | this user: no `NCRYPT_MACHINE_KEY_FLAG` [44]. No administrator rights are needed (seen in [58]) |
| Kind | RSA, 2048 bits, usage "decrypt" only, both set before `NCryptFinalizeKey` [45] |
| Not set, on purpose | no PIN and no UI policy (no window, no lockout); no tie to the PC's measured start-up state, the PCR values (each firmware update would lock the secrets); no export policy: the provider takes only the archiving flags there [46], and a key made without them stays in the chip, which the check below proves |
| Where it is | in a file in the user's local profile, `Microsoft\Crypto\PCPKSP` [46]. The private part in it is encrypted by the chip and is of no use elsewhere |

**When it is made.** At the first `put`, or `unlock`, of a store with `in_hardware()`. A `get` never makes one. An app that never asks for the chip never touches it.

**Every call opens the key by its name and frees it at the end.** A handle kept for longer could outlive a `clear` by another process of the app.

**Every open checks that the key was made in this chip and cannot leave it.** The half exports `BCRYPT_OPAQUE_KEY_BLOB` and reads the key's public part in it, strictly: TPM 2.0, RSA, 2048 bits, and the attributes `fixedTPM` (`0x00000002`) and `fixedParent` (`0x00000010`) both set. Microsoft's own sample reads them in this way [46]: after a header of 4-byte numbers, lowest byte first (the mark `0x4D504350`, the header's length, the type 2 for TPM 2.0, the flags, the length of the public part, and more), comes the public part, highest byte first: 2 bytes of length, 2 bytes of type (`0001` is RSA), 2 bytes for the name algorithm, 4 bytes of attributes. A blob that is cut, or whose lengths do not fit, is `Unavailable`. A chip refuses to import a key that has either of them, and refuses to be given the private part of an RSA key it makes [68]. So a key with both was made in this chip. Without the check, a program that ran once before the app could plant a key whose private part it knows, and later read a copy of the disk. To ask for the private part and see a refusal is not enough: a planted key can be imported so that it refuses too.

**Every put tries the key before it replaces a file:** it unwraps the `K` it just wrapped, and compares. Wrapping needs the public part only, so without this step a put on a dead key would succeed and the secret would be gone at the next read.

**When is a key dead?** Only by a code on a closed list, which holds nothing before it was seen on a machine:

| Code | Its text [65] | |
| --- | --- | --- |
| 0x8028009F | "Integrity check failed" | candidate |
| 0x8029040E | "import or load a key under an incorrect storage parent" | candidate |
| 0x80090016 at opening **and** 0x8009000F ("already exists") at making | "Keyset does not exist" | candidate |
| 0x80090030, 0x80290401 | not ready | **never** dead: `Unavailable` |
| 0x80280800, 0x80280922, 0x8028400B | busy, could not start the command, the service is still starting | **never** dead: `Unavailable` |
| 0x80280921 | locked out | **never** dead: `Unavailable` |
| 0x80290422 | the handle was lost "due to a hardware or firmware issue" | **never** dead: `Unavailable` |
| every other code | | `Unavailable` |

The third candidate was seen by a user on Microsoft's forum after a disk image was moved to another PC. **That key was one of the software provider** [57]. After a new mainboard, 0x80090016 is the code seen with the chip [56].

**A chip that refuses SHA-256** shows itself at the first trial of a key just made. Candidates, by their texts alone: 0x80090029, 0x80290405, 0x80280083, 0x80280092 [65]. The key just made is deleted in every failed first trial; the answer is `NoHardware` for these codes once confirmed, and `Unavailable` for others. The half remembers the refusal for the run, so that not every put makes a key first.

**What may be deleted or replaced: this table is the one place that says it.**

| State | The key | The files | `get` of a file under the chip | `put` with `in_hardware()` |
| --- | --- | --- | --- | --- |
| no chip | nothing | nothing | `NoHardware`; `Unavailable` for a store of `any_strength()` | `NoHardware` |
| not ready, busy, locked out | nothing | nothing | `Unavailable` | `Unavailable` |
| key not found | a put makes one, **never over an existing one** (no overwrite flag) | nothing | `KeyLost` | works |
| key dead by the confirmed list, or read whole and failing the check above | a put makes one over it **only when no file hangs on it** | nothing | `KeyLost` | works, or `KeyLost` when a file hangs on it |
| another key than the file was made with (section 6.3, `I`) | nothing | nothing | `KeyLost` | works |
| **anything unknown** | **nothing** | **nothing** | `Unavailable` | `Unavailable` |
| a key just made fails its first trial | that key is deleted | nothing | | as above |
| the app calls `delete` | nothing | that name's file | | |
| the app calls `clear` | deleted, where it can be opened | all | | |

**Which files hang on the key:** a secret's file hangs on the key unless its first two bytes are `01 01`. One that cannot be read, or has another version or kind, hangs on it. If the folder cannot be listed, the answer is `Unavailable`. Temporary files do not count.

**Two processes of one app.** No source says what happens when two processes finish a key of the same name at once. So making the key, deleting it, and each put under it happen while the process holds the file `chip.lock` in the secrets' folder, opened with no sharing. A process waits for it at most `MAX_CHIP_LOCK_WAIT_MS` (5,000), then answers `Busy`: the call's own 10 s start earlier, so a longer wait would always reach the app as `TimedOut`. A killed process frees it. The file is empty and stays. A `get` takes no lock; when it is about to say `KeyLost`, it reads the file once more, and starts again if the file changed or is gone, since another process may have called `clear`.

**`clear`** deletes the key first (`NCryptDeleteKey` [44]), then the files. It looks for the key when `chip.lock` exists or a file of kind `02` does. No chip and no key count as done; any other failure is answered after the files are gone. **With the chip switched off, the key's file stays:** once the chip is on again, old backups of the secrets open again on this PC. The docs say: call `clear` once more then. **An uninstall leaves the key's file** too, as it leaves the secrets' files (section 3.3).

**No window.** Every call that takes it has `NCRYPT_SILENT_FLAG`: "If the provider must display the UI to operate, the call fails" [44]. A key without a UI policy has nothing to ask.

**How long it takes.** Making the key: a separate chip needs "seconds on average", and "it can take minutes or longer" [53]; two chips inside processors needed 414 and 2,129 ms (median) [53]. Using it: Chromium's code says of a signature with a key in the chip: "this may take a second or more" [55]. So:

- A put that has to make the key can run into the 10 s. It answers `TimedOut`, the chip goes on, calls answer `Busy` until it is done, and then the key is there.
- **`unlock` has no deadline and makes the key too.** The guide tells an app to call it once, when the user sets the app up, on a worker thread.

**The chip's lockout.** A TPM 2.0 locks after 32 failed **authorizations** and forgets one every 10 minutes [49]. Our key has no authorization value, so our use has nothing to fail, and such keys "can be used when the TPM is locked" [49]. A lockout caused by someone else, for example by wrong Windows Hello PINs, should not reach us (unverified: U6).

### 3.6 What each protection stops

"Copy" means a copy of the disk or of the user's profile, read on another machine.

| | Basic | Basic plus the security chip |
| --- | --- | --- |
| A stolen disk or a copy, password not known | as strong as the password | **stopped** (*) |
| A copy, with the Windows password | **not stopped** | **stopped** (*) |
| A copy, with an empty password or automatic sign-in | **not stopped** | **stopped** (*) |
| A copy, with the domain's backup key | **not stopped** [19] | **stopped** (*) |
| The whole PC stolen, switched off | as strong as the password | the same: the thief has the chip too |
| **Another program of the same user** | **not stopped** | **not stopped.** It asks DPAPI and the chip as the app does: Microsoft's sample tool (`PcpToolDecrypt`) opens a key by its name alone, in a new process [46]. The W3C expects the same of a browser's keys in a TPM [54] |
| Such a program deletes the secrets or the key | **not stopped** | **not stopped** |
| An administrator of the running PC, or of the domain with access to it | **not stopped** | **not stopped**: can act as the user |
| A program or person that writes a false secret | **not stopped** | **not stopped** (section 3.4) |

(*) **Unless the page file, the hibernation file or a crash dump holds it.** Windows can write a program's memory there, and with it a secret in use. The chip does not help there: encrypt the disk (BitLocker).

| What happens to the PC | Basic | Basic plus the security chip |
| --- | --- | --- |
| The user changes the password | works | works |
| An administrator resets the password | may be lost (section 3.3) | the same |
| The chip is cleared | works | **lost for good:** a clear "causes you to lose all created keys associated with the TPM" [50] |
| A new mainboard, or the disk moved to another PC | works with the user's sign-in | **lost there**; a disk put back into its old PC works again |
| The disk cloned to a second PC | works in both | works in the first only |
| A firmware update of the PC, or a new processor | works | should work, since the key is not tied to the PC's measured state. **Some updates clear the chip, and then the secrets are lost:** an update of the chip's own firmware can need a clear [60], and users report that AMD's firmware chip asked for a reset after a BIOS update or with a new processor (user reports [66]) |
| The profile restored from a backup on the same PC | works | works, when the key's file was in the backup too |
| The chip switched off in the firmware's settings | works | not readable until it is on again: `NoHardware`, or `Unavailable` for a store of `any_strength()` |
| A virtual machine | works | works when it has a virtual TPM. **That chip is software of the host** [52]: who runs the host can copy it with the machine. `security()` cannot tell |
| Windows 11 | works | a TPM 2.0 is a requirement [52] |
| Windows 10 | works | new models have had to have a TPM 2.0 since 28 July 2016 [51]; an older PC can have none, or 1.2 |
| Windows on Arm | works | the same calls: Windows "uses any compatible TPM in the same way" [51]. Not tried |

### 3.7 What no source settles, and the test for it

SS-0D is a script on two real PCs, one with a separate chip and one with the chip inside the processor, before anything is built. SS-8C is a finished test program on a real PC and, if the maintainer allows one, in a virtual machine.

| | Open | What is known | The test |
| --- | --- | --- | --- |
| U1 | Does the chip's provider unwrap OAEP with SHA-256? | The call is documented for every provider [44], the chips have it [53], and an open tool does it on one real PC [58]; the tool's author expects chips that refuse | SS-0D on both PCs. If not: the construction comes back to the maintainer |
| U2 | How long making and using the key takes on common PCs | section 3.5 | SS-0D and SS-8C, 10 runs each |
| U3 | What the service and the provider say with no chip, right after a start, and after sleep | the texts of the codes [64][65] | SS-0D records the service's answer beside the provider's code each time; GitHub's Windows machine for "no chip" (U9) |
| U4 | The codes of a dead key, and whether the overwrite flag replaces one that does not open | the candidates of section 3.5 | SS-8C, in the virtual machine: the chip cleared, and a clone with a new chip. On the real PC: a byte of the key's file changed |
| U5 | Does the provider give `BCRYPT_OPAQUE_KEY_BLOB` for its own key and for an imported one, with the attributes as expected? | documented for Windows 8 [46]; Chromium exports it today [55] | SS-0D reads its own key and imports an outside key both ways, exportable and not. `PCP_EXPORT_ALLOWED`, a `BOOLEAN` [46], is recorded beside it and decides nothing |
| U6 | Can our use raise the lockout count? | section 3.5 | SS-0D records whether the key has the attribute `noDA` (`0x00000400`); SS-8C: `LockoutCount` of `Get-Tpm` [59] before and after 100 unwraps of wrong bytes |
| U7 | Two processes that finish one name at once | none found; the lock makes it harmless | SS-8C records it, with the lock left out |
| U8 | A new mainboard, a firmware update, a new processor, Windows 10, Arm | section 3.6 | only with such a PC; "not checked" in the docs until then. A virtual machine on an Apple Mac would be Windows on Arm |
| U9 | Have GitHub's Windows machines a TPM? | A project's tests failed there in December 2026 because there was none [61]; a request for one is open since 2021 [61] | one step in a workflow: `Get-Tpm`, and `tpmtool getdeviceinformation` |
| U10 | Does CNG wipe its own copy of `K` in `BCryptDestroyKey`? | not documented | none; it counts as not wiped (section 8.4) |
| U11 | Can `PCP_TPM_IFX_RSA_KEYGEN_VULNERABILITY` be read on every PC? | its name and its values 0, 1 and 2 are in Windows' header; no page describes it | SS-0D. **If a healthy PC does not know the property,** the rule "cannot be read is `Unavailable`" would shut the chip out there, and comes back to the maintainer |
| U12 | The codes of a chip that refuses SHA-256 | four candidates, section 3.5 | only when such a chip turns up; `Unavailable` until then |
| U13 | Which digest names the key inside the chip (its "name algorithm"), and where the key's file lies on today's Windows | the folder is documented for Windows 8 [46] | SS-0D records both |

## 4. Linux

### 4.1 The ways

| Way | Finding | Verdict |
| --- | --- | --- |
| **The Secret Service**, `org.freedesktop.secrets` on the session bus, through `zbus` | several programs offer it (below). The service stores and encrypts | **chosen** |
| The Secret portal, `org.freedesktop.portal.Secret` | made for sandboxed apps; gives one secret per app, with which the app encrypts its own data [24] | after 0.1.0: it needs a cipher crate, and Flatpak is not in 0.1.0 (question 3) |
| The kernel's user keyring | shared by all processes of the user and gone with the user's last process [25] | rejected: it does not outlast a restart |
| A TPM through `tpm2-tss` | a C library, a daemon or device rights | rejected for now, not studied further |
| A file under a key we keep beside it | plaintext with extra steps | rejected |

What a system has:

| Service | What is known |
| --- | --- |
| GNOME Keyring | takes the plain transfer; finds items of locked keyrings |
| KWallet, KDE Frameworks 5.100 or later (Debian 12 has 5.103, Debian 13 has 6.13 [26]) | takes the plain transfer [23]. **It writes the attributes to a plain file**, `<wallet>_attributes.json` [23]: names and app ids are readable there with the wallet closed |
| KWallet, 5.97 to 5.99 | refuses the plain transfer [23]: every call answers `Unavailable` |
| KWallet before 5.97 | no Secret Service |
| KeePassXC | **finds nothing in a locked database** [40]; gives a prompt object for every new item, also when it has nothing to ask [40]; may ask the user before an app reads an item, for this connection |
| oo7 | a newer service in Rust; takes the plain transfer [41]. Not tried |
| Sway, a bare session, a server | only what the user installed |
| Flatpak | the bus is filtered by default [27]; without an extra permission the name is not reachable |

**Where none is there, every call answers `Unavailable`.** Nothing is written anywhere.

### 4.2 The calls

- **One connection** for the half's life, made at its first call and ended at its close. The specification lets a service unlock "just for a single client application" [28], and KeePassXC does so for each connection [40], so a new connection for each call could ask the user each time.
- **The transfer is `plain`**: "does no encryption whatsoever" [28]. The secret crosses the user's own bus socket. The other way, `dh-ietf1024-sha256-aes128-cbc-pkcs7`, uses a 1024-bit group and no authentication, and needs three new crates. It would guard against a program that can watch the user's bus. Such a program runs as the user and can ask the service itself.
- **An item** has the attributes `xdg:schema` = `framebind.secure_store`, `app` = the app's id and `name` = the name, and the content type `application/octet-stream`. With a `text/` type KWallet turns the bytes into a string [23], which would damage a key. The label is `<name> (<app id>)`, which the user sees in the keyring's window.
- **The app's id is required** (section 5.1).
- Every reply is checked: types, sizes, object paths, and that it comes from the program that owned the name when the session was opened. An empty value is `Corrupt`.

**What a search means.** The half reads `Locked` of every collection first. When none is open it answers `Locked` and does not search. No collection at all is the same case: a KeePassXC with no database open shows none, and on a new desktop `unlock()` makes the first one. (KeePassXC's search can open its unlock window.) A search covers every collection and answers unlocked and locked matches.

| Unlocked matches | Locked matches | Any collection locked | `get` | `put` | `delete` |
| --- | --- | --- | --- | --- | --- |
| none | none | no | `None` | creates | false |
| none | none | **yes, or there is no default one** | **`Locked`** | creates when the default collection is open, else `Locked` | `Locked` |
| none | one or more | | `Locked` | `Locked` | `Locked` |
| one | none | | the value | replaces | deletes |
| **one or more** | **one or more** | | **`Locked`**: the locked one may be the newer | `Locked` | `Locked` |
| several | none | | the newest by `Modified`; `Corrupt` when two are equally new and differ | replaces, then removes the older ones | deletes every one |

`clear` deletes every open match, then answers `Locked` if a match or any collection is locked, or there is no default collection.

- **Why "no match, but something is locked" is `Locked`:** a service may not search what is locked, as KeePassXC does not. A `None` would tell the app that its key is lost. The cost: a user with a second keyring that stays locked gets `Locked` from `get` and `delete` for a name that was never stored, and `unlock` asks for that keyring too.
- **One case is left.** With one unlocked match and a locked database whose service does not mention it, the value is given. A newer one in the locked database is not seen.
- **`put`** (changed when it was built, section 11.7) writes over the newest match with `SetSecret` and deletes the others it had found. With no match it calls `CreateItem` with `replace = true`, so that two writers of a new name end with one item. Then it searches again and deletes every other match that is older than its own (of two with the same time, the one whose object path sorts first counts as the older). A kill in between leaves two, and the newest wins.
- **A new item can need a prompt object.** The specification allows it [28], and KeePassXC always does [40]. When the collection is unlocked, the put runs that prompt and waits at most `MAX_CREATE_PROMPT_MS` (2,000 ms). Past it the prompt is dismissed and the answer is `Locked`. **The dismissal does not close the window** of KeePassXC or KWallet, and a late "yes" there still counts (section 11.8). **A delete is the same** (found when it was built): KeePassXC gives a prompt for every deleted item too, and deletes nothing until it ran [40]. These are the two places where a call other than `unlock` could let the service show a window for a moment.

### 4.3 Who can read it, and who can write it

GNOME's own FAQ: "Any application that executes with the same user's privileges can get access to any of the user's keyrings" [29]. More points:

- **Such a program can also store a value under our name** (section 8.2).
- **A keyring with an empty password is written to disk unencrypted.** GNOME Keyring's code does this (`gkm-secret-collection.c:908-912` [30]). A user who turned on automatic sign-in may have one. The service does not say so, so the key's place reads `Unknown`.
- **A program can pretend to be the service** when none runs, by taking its name on the bus. It then gets what the app stores. It has to run as the user.
- **Backups of the home folder** hold the keyring's files, encrypted under the keyring's password.

### 4.4 The real services in a test

Read on 2026-12-27 for SS-7, in Debian 13's package list and in the programs' sources. **Nothing was installed and nothing was run,** so each way below is unverified until SS-7 runs it. The sizes are what a bare Debian 13 would gain, without recommended packages; on a machine that has some of them it is less [73].

| | GNOME Keyring | KWallet | KeePassXC |
| --- | --- | --- | --- |
| Package | `gnome-keyring` 48.0 | `kwallet6` 6.13.0 (the program is `kwalletd6`) | `keepassxc-minimal` 2.7.10 |
| With all it needs, and `dbus-daemon` | 128 packages, 44 MB to load, 180 MB on disk | 178 packages, 96 MB, 375 MB | 116 packages, 90 MB, 345 MB |
| Licences (Debian's copyright files) | GPL-2+ and LGPL-2.1+, small parts under others | LGPL-2.0, 2.1 and 3.0, small parts BSD and CC0 | GPL-2 or GPL-3, with parts under LGPL, MIT, BSD and others |
| With no screen | `gnome-keyring-daemon --unlock --components=secrets` reads the password from its input and makes the login keyring [74] | `QT_QPA_PLATFORM=offscreen`. Its first wallet needs a window, except through the way the sign-in uses: `PAM_KWALLET5_LOGIN` set, and `--pam-login` with a pipe (56 bytes) and a socket, which makes and opens the wallet [75] | `QT_QPA_PLATFORM=offscreen`, a settings file with `[FdoSecrets] Enabled=true` and `ConfirmAccessItem=false`, and `--pw-stdin`. The database has to name the group it shows (`FDO_SECRETS_EXPOSED_GROUP`): made once from an XML file with `keepassxc-cli import` [76] |
| What cannot be tried so | its prompts | its prompts | its unlock window |

All three together are 275 packages, 146 MB to load and 578 MB on disk. They are used by tests only: nothing of them is in a crate or an app, so their licences bind nothing we ship.

**How a test runs:** `dbus-run-session` gives a bus of its own that ends with the test, and `HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME` and `XDG_RUNTIME_DIR` point to a new empty folder. One service at a time, since each takes the name `org.freedesktop.secrets`. Prompts stay with the fake service of SS-7.

**A container is enough.** The services need a bus, a home folder and no hardware, and Debian 13 is the image `scripts/desktop/Containerfile` starts from. So the packages go into a second image for this test and not onto the machine. Whether the Linux machines have Podman, and let an ordinary user run it, was not looked at. If not, Podman itself would be the one thing to install there. The maintainer is asked (section 12).

## 5. One API

### 5.1 The names

Rust crate `framebind-plugin-secure-store`, channel `framebind.secure_store` (secret on both halves, [D-PLUGIN-21](../decisions.md#d-plugin-21)). Halves: Kotlin `:plugin-secure-store`, `framebind-plugin-secure-store-apple`, `framebind-plugin-secure-store-desktop`.

```rust
// There is no `SecureStore::new()`. The developer names the strength (question 4).
let store = SecureStore::app_only();               // no other program of the user can read it
let store = SecureStore::app_only().in_hardware(); // and its key is held by hardware
let store = SecureStore::any_strength();           // whatever the platform has
let store = SecureStore::any_strength().in_hardware(); // the same, and its key is held by hardware

store.put("refresh-token", &bytes, &cancel)?;       // Result<(), SecureStoreError>
store.get("refresh-token", &cancel)?;               // Result<Option<Secret>, _>
store.delete("refresh-token", &cancel)?;            // Result<bool, _>: whether it was there
store.clear(&cancel)?;                              // every secret of this app
store.security(&cancel)?;                           // Result<StoreSecurity, _>
store.unlock(&cancel)?;                             // may show the system's prompt; waits for the user
```

**Where a store is made.** The two constructors run on the UI thread, inside the runtime, and panic elsewhere, as `FilePicker::new` and `Https::new` do: they take the app's connection to its plugins, which no other thread can find. (The E7 plan says "any thread"; that cannot be built.) A store is `Clone`, `Send` and `Sync`. `in_hardware(self)` gives a new one. An app makes its stores once and hands clones to its worker threads, where every call runs. Making a store sends nothing.

[D-PLUGIN-21](../decisions.md#d-plugin-21) made the same choice for a channel: no default, because a forgotten word would be a silent weakness.

Registration, one line per platform crate:

```rust
.platform_half(framebind_plugin_secure_store_apple::SecureStoreHalf::new())
.platform_half(framebind_plugin_secure_store_desktop::SecureStoreHalf::new(APP_ID)?)
```

`APP_ID` is the id that the app's window has (`desktop.id`). The desktop half turns it into lower case first, on both systems: **two ids that differ in case only are one app.** Windows' folder names ignore case [42], so anything else would let two apps share a folder without knowing it. A changed id finds none of the old secrets. A bad id is refused at start.

### 5.2 What stays from the E7 plan

`Secret` (wiped on drop, `Debug` prints its length), the name rule (1 to 64 bytes of `a-z0-9._-`, not starting with a dot), secrets of 1 to 16,384 bytes, at most 256 names, blocking calls from a worker thread, the deadline of 10 s, and the start-up rule: no call while the first screen is built. The cap of 256 is checked only when a put finds that its name is new, so a repeated put costs no count.

### 5.3 What the app learns: `security()`

Two answers, since "where is the key" does not say "who can use it":

- `readers: Readers`: `ThisApp` or `AnyProgramOfTheUser`.
- `key: KeyHolder`: `StrongBox`, `TrustedEnvironment`, `SecureEnclave`, `Tpm`, `Software`, `SignInPassword`, `Unknown`, `NotMade`.

| Platform | `readers` | `key` | How it is known |
| --- | --- | --- | --- |
| Android | `ThisApp` | from `KeyInfo` (section 5.10); `NotMade` before the first put | asked of the Keystore |
| iPhone, Catalyst, Mac with a profile | `ThisApp` | `SecureEnclave` | Apple's document [6], not an API |
| The simulator | `AnyProgramOfTheUser` | `Unknown` | section 2.5 |
| Windows, `any_strength()` | `AnyProgramOfTheUser` | `SignInPassword` | the design |
| Windows, with `in_hardware()` | `AnyProgramOfTheUser` | `Tpm` (and the sign-in password); `NotMade` when the key is not found; `Unknown` for a key that does not open or fails the check; `SignInPassword` where there is no chip | the half opens the provider and the key, and does not try the key: `Tpm` says where the key is, not that it works. A chip that is not ready: `Unavailable` |
| Linux | `AnyProgramOfTheUser` | `Unknown` | the design; the service does not say |

`ThisApp` includes other apps of the same developer that the developer put in the app's group (Apple). On a Mac it holds for a build with the hardened runtime (section 2.1). It never means "not root". Both enums and the struct are `#[non_exhaustive]`. On Windows the answer depends on what the store asks for, so the request carries the switches too.

### 5.4 How a weaker store is refused

`app_only()` needs `ThisApp`, except in a simulator build (section 2.5). `in_hardware()` needs `StrongBox`, `TrustedEnvironment`, `SecureEnclave` or `Tpm`; `Unknown` does not pass. The two switches are independent, and travel in every put, get, `security` and `unlock`. `app_only` is judged first.

- **`NoHardware` says that this device has no hardware that can hold the key** (new on 2026-12-27; it was `TooWeak`). A put and a get of a store with `in_hardware()` answer it on a PC without a usable chip (section 3.5 says when that is certain; a chip that is not ready is `Unavailable`), on Linux, in the simulator, and on an Android device whose key is software, also when that key is an old one.
- **A put is checked before anything is stored.** On Android the half makes the key, reads its level, and deletes a key it just made when the level does not pass. A put protects the secret the way **its own** store asks for, whatever protected the old value. **One file it does not replace:** one whose version or kind is unknown. The put answers `UnknownVersion`, and the file stays until the app calls `delete` or `clear`.
- **A get is checked for the secret it finds, not only for the store.** A file says by its kind byte (Windows) or its key id (Android) what protects it. So a secret that was stored in a weaker way by an earlier version, or by `any_strength()`, answers `TooWeak` to a store that asks for more, even where new secrets would pass. A store that asks for less reads both.
- **`delete`, `clear` and `security` are never refused for the strength**, also in a store that is too weak. An app must be able to remove what should not be there.
- **`unlock` is refused as a put is,** before a window shows: a store that may not be used is not opened.
- An unknown switch is `TooWeak` for a put, a get and `unlock`: an older half cannot promise what it does not know. `security` promises nothing, so it answers for the switches it knows.

So `app_only()` works on Android, iPhones and a properly signed Mac, and stores nothing on Windows and Linux. This sentence is at the top of the docs.

### 5.5 Prompts, locks and threads

- **Put, get, delete, clear and security ask the user nothing.** Where the system would have to, they answer `Locked`. The one exception is KeePassXC's prompt for a new and for a deleted item (section 4.2), whose window can stay after the call.
- **`unlock` is the one call made to show the system's window.** It has no deadline and waits for the user, a cancel or the app's end, as the file picker does. On Linux it unlocks every locked collection and every locked item of ours, makes the default collection when there is none, and runs the prompts; a dismissed one is `Refused`, and a cancel sends `Dismiss`. A service that dies while its prompt shows ends the call with `Unavailable`. On Android, Apple systems and Windows there is nothing to show: it answers whether the store can be used now. On Windows with `in_hardware()` it also makes the chip's key when there is none, and tries it, for as long as the chip needs (section 3.5). For a dead key it does what a put does: a new one when no file hangs on it, else `KeyLost`.
- **Threads.** The half's concurrency is 1, so calls keep their order. `unlock` runs on a thread of its own, `framebind-store-unlock` (at most one; a second call is `Busy`), so a waiting prompt does not hold a put. The hooks `cancel` and `close` only signal (the rule of the [plugin halves design](2026-12-23-plugin-halves-apple-desktop.md), section 3.4).
- **After a call that ran out of time** its work can still be running in the system. Until it ends, the next call, `unlock` included, answers `Busy` at once and does not wait its own 10 s. The same holds after a call that the app cancelled. A call that ran out of time may still have stored. The docs say so.

### 5.6 One error set

| Error | Meaning | Android | Apple | Windows | Linux |
| --- | --- | --- | --- | --- | --- |
| `Unavailable` | no store here, or not now for a reason we do not know. Also: no half is registered, the two halves do not understand each other (section 5.9), or the half failed | Keystore error (section 5.10) | no keychain; an app extension | every code not listed below | no service, no bus, no plain transfer |
| `NotSigned` | the app's signature gives it no keychain | | -34018 | | |
| `TooWeak` | below what the developer named | | | with `app_only`; a secret kept the basic way, asked for with `in_hardware` | with `app_only` |
| `NoHardware` | hardware was asked for, and none here can hold the key | software key | the simulator | no usable chip | always |
| `Locked` | there, but not now | before the first unlock | phone locked | | keyring locked, or none yet |
| `Refused` | the user said no | | | | prompt dismissed |
| `KeyLost` | stored, and its key is gone | key missing | does not occur | 0x8009000B; the chip's key is gone, dead or another one | |
| `Corrupt` | stored, and changed or damaged | tag or format | does not occur: `None` | 13, 87, digest, tag or format | a malformed item |
| `UnknownVersion` | stored by a newer version of the app, in a form this one does not know. Never said of a message between the halves | `Corrupt`, as approved; the change is proposed (section 12) | does not occur | a version above `01`, or an unknown kind | does not occur |
| `BadName`, `Empty`, `TooLarge`, `Full` | the caller's input | same | same | same | same |
| `Io`, `Busy`, `Cancelled`, `TimedOut`, `Closed` | the call itself | same | same | same | same |

**No error deletes anything and none leads to a weaker store.**

**On Windows only listed codes are final.** Microsoft names 13 (`ERROR_INVALID_DATA`) and 87 (`ERROR_INVALID_PARAMETER`) for damaged data [32]. 0x8009000B (`NTE_BAD_KEY_STATE`) is a master key that cannot be opened: seen after an administrator's reset, with the key's file away, and for a file of another user (section 11.12). Everything else is `Unavailable`, which an app may try again; 0x80090345 is the known example, a PC without a domain controller [31].

**What the docs tell an app to do:**

| Answer | The app |
| --- | --- |
| `Unavailable`, `Locked`, `Busy`, `TimedOut` | tries again later; the secret may be fine. If `Unavailable` or `Locked` lasts, the app lets the user sign in without the stored secret. It makes no new key for old data. |
| `KeyLost`, `Corrupt` | cannot use the secret now, and asks the user again. **It does not overwrite a secret that has no other copy:** a restored password or profile can make it readable again |
| `KeyLost` from a **put** (Windows with the chip only) | the chip's key cannot be used on this PC and old secrets still hang on it. The app deletes only the names whose value it can get again (section 5.8). A secret with no other copy stays until the user decides: a disk that was moved works again in its old PC. Not `clear`, which takes everything |
| `UnknownVersion` | keeps the file and makes no new key for old data: the app is older than the file. It asks the user to update the app. `delete` is the way to give the secret up |
| `NoHardware` | decides by itself: keep the secret the basic way with a second line of code (section 5.8), or keep nothing and ask for the password |
| `TooWeak` | with `app_only`: this platform cannot do it, so the app keeps nothing. With `in_hardware`: the secret is there and is kept the basic way; the app moves it (section 5.8) |
| `None`, while the app has data that needs the secret | treats it as lost, not as a first start |

### 5.7 A process that dies, two processes, backups, uninstall

| | Android | Apple | Windows | Linux |
| --- | --- | --- | --- | --- |
| Killed inside a put | old or new value: temporary file, sync, rename | the keychain's own step | as Android | old value, new value or both; the newest wins |
| Killed inside `clear` | some secrets left; call again | one delete call | some left, those under the chip already dead; call again | some left; call again |
| Two processes, one name | they take turns under a lock file; the last write wins | last write wins | last write wins; each write has a temporary file of its own | last write wins |
| A backup | left out [E7 plan] | in an encrypted backup, usable on the same device only [11] | the files and the user's DPAPI keys are both in the profile | the keyring's files |
| **After `clear`** | the key is gone, so every old copy is dead | old backups: same device only | **old copies in backups can still be opened** with the user's keys; under the chip only on this PC, and only when the backup has the key's file too, or `clear` ran while the chip was off (section 3.5) | **the same**, with the keyring's password |
| Moved to a new device | gone, `KeyLost` if a file gets there | gone, reads `None` | not readable without the user's keys; under the chip not at all (`KeyLost`) | goes with the home folder |
| After an uninstall | gone: the package manager has the Keystore clear the app's keys [33] | stays; a new install on an iPhone erases it (section 2.4) | stays | stays |

On Windows, Linux and the Mac an app should offer "delete my data", which calls `clear`.

### 5.8 Windows: the two protections, as a developer writes them

```rust
// Basic: Windows' encryption for the signed-in user.
let basic = SecureStore::any_strength();

// Basic plus the PC's security chip. Refused with `NoHardware` where there is none.
let chip = SecureStore::any_strength().in_hardware();
```

**What the names say.** `in_hardware()` is right on every platform: the key is held by hardware, so a copy of the data is worth nothing elsewhere. `any_strength().in_hardware()` reads a little oddly, "any strength, but in hardware". It means "I accept that other programs of the user can read it, and I want the key in hardware". The crate's docs show the two lines side by side and say under them, first: **the chip does not keep other programs of the user out.** The names the maintainer approved (Q4) stay.

**The chip where there is one, the basic way elsewhere.** The app writes this itself; no call does it silently. The example is whole and can be copied:

```rust
use std::sync::{Arc, Mutex, PoisonError};

use framebind_core::plugin::CancelToken;
use framebind_plugin_secure_store::SecureStoreError::{self, KeyLost, NoHardware, TooWeak};
use framebind_plugin_secure_store::{Secret, SecureStore};

/// Every name under the chip whose value this app can get again, here by a new sign-in. A secret
/// with no other copy is not in this list: it stays until the user decides.
const NAMES: [&str; 1] = ["refresh-token"];

/// Made once on the UI thread, where the app builds its root. A worker thread gets a clone.
#[derive(Clone)]
struct Stores {
    basic: SecureStore,
    chip: SecureStore,
    /// Held through each `save` and `load`, so no move puts an old value over a newer one.
    turn: Arc<Mutex<()>>,
}

impl Stores {
    fn new() -> Stores {
        let basic = SecureStore::any_strength();
        let chip = basic.clone().in_hardware();
        let turn = Arc::default();
        Stores { basic, chip, turn }
    }
}

/// On a worker thread, as `load` is.
fn save(
    stores: &Stores,
    name: &str,
    value: &[u8],
    cancel: &CancelToken,
) -> Result<(), SecureStoreError> {
    let _turn = stores.turn.lock().unwrap_or_else(PoisonError::into_inner);
    put(stores, name, value, cancel)
}

/// Called at each start. A secret that is still kept the basic way moves to the chip.
fn load(
    stores: &Stores,
    name: &str,
    cancel: &CancelToken,
) -> Result<Option<Secret>, SecureStoreError> {
    let _turn = stores.turn.lock().unwrap_or_else(PoisonError::into_inner);
    let Stores { basic, chip, .. } = stores;
    match chip.get(name, cancel) {
        Err(NoHardware) => basic.get(name, cancel),
        Err(TooWeak) => {
            let secret = basic.get(name, cancel)?;
            if let Some(value) = &secret {
                // If this fails, the basic one is still there, and the next start tries again.
                let _ = put(stores, name, value.expose(), cancel);
            }
            Ok(secret)
        }
        other => other,
    }
}

/// Only in the turn of `save` or `load`.
fn put(
    stores: &Stores,
    name: &str,
    value: &[u8],
    cancel: &CancelToken,
) -> Result<(), SecureStoreError> {
    let Stores { basic, chip, .. } = stores;
    match chip.put(name, value, cancel) {
        // No chip in this PC. To keep it the basic way is this app's own choice.
        Err(NoHardware) => basic.put(name, value, cancel),
        // The chip's key is gone, or the disk came from another PC. What hangs on the old key
        // cannot be read on this PC, so what the app can get again makes room for a new key. While
        // another secret still hangs on the old one, this put is `KeyLost` again.
        Err(KeyLost) => {
            for old in NAMES {
                if matches!(chip.get(old, cancel), Err(KeyLost)) {
                    chip.delete(old, cancel)?;
                }
            }
            chip.put(name, value, cancel)
        }
        other => other,
    }
}
```

- **Only `NoHardware` leads to the basic way.** A chip that is there and fails, or is not ready yet, answers `Unavailable`, and the app tries again. Whoever can switch the chip off in the PC's firmware can lead such an app to the basic way, so an app that must never go there leaves that line out.
- **After the chip was cleared,** `load` answers `KeyLost`, the app lets the user sign in, and `save` stores the new token. Without the `KeyLost` arm every later `save` would fail, on this PC for good.
- **The move from basic to the chip** runs at each start, because a secret can get there late: from an older version of the app, or from a day when the chip was off. The put replaces the file in one step.
- **Two threads or two processes.** Between the read and the put of a move, another one can store a newer token, and the move then overwrites it with the older one. The lock in `Stores` keeps two threads apart. An app that runs twice at once makes the move in one process only.
- **The old copy is not undone:** backups and unused parts of the disk can still hold the file of the basic kind. Where that matters, the app gets a new token or key and stores that.

**Back to basic:** `basic.get`, then `basic.put`. The chip's key stays until `clear`. An app that mixes the two stores should know that a `basic.put` over a secret under the chip makes it a basic one.

**On the other platforms** the two lines store in the same way; `in_hardware()` only refuses. It passes on iPhones, on a Mac with a profile and on Android devices with a hardware Keystore. On Linux it always answers `NoHardware`, so the example keeps the secret in the keyring there.

**A vault: what the docs recommend.** *Do not keep a key that opens the vault by itself on Windows, with either protection. Keep it only encrypted under the user's password or PIN.* Any program the user runs can read this store without a question. Bitwarden's Windows app made this mistake until version 2023.4.0: it stored "biometric keys in Windows Credential Manager, accessible to other local unprivileged processes" [62]. Testers opened vaults with it, from any program of the user, and from outside with the domain's backup key [62]. The chip would have stopped the second and not the first. The same holds on Linux. A token that the server can take back is what this store is for.

**What the app's user notices:**

| | Basic | Basic plus the security chip |
| --- | --- | --- |
| Every day | nothing | nothing; a read can take part of a second |
| At set-up | nothing | the first time can take some seconds, seldom a minute |
| After a new Windows password | nothing | nothing |
| After the chip was cleared, or the PC got a new mainboard | nothing | signs in to the app again |
| After moving the disk or the profile to a new PC | often nothing | signs in to the app again |
| On a PC without a chip | nothing | what the app chose: nothing, or a password at each start |

### 5.9 The messages and the engine, exactly

Written by the desk checks of 2026-12-27, for SS-5 and for every half after it. The numbers are free to choose and are fixed here, so that the Rust and the Kotlin half agree. `plugins/secure-store/wire-vectors.txt` repeats them.

**Every request and every reply starts with a version byte, `01`,** also those with nothing behind it. The two halves are published apart, so an app can have two versions of them. A changed layout or a new value of an enum takes the next number. A reader takes the numbers it knows; any other is a bad message and is never guessed at. *Proposed for later versions:* a half answers in the version of the request, so that a newer half still serves an older app half.

| Method | Request, after the version | Reply, after the version |
| --- | --- | --- |
| 1 `PUT` | `u8` switches, `str` name, `bytes` secret | nothing |
| 2 `GET` | `u8` switches, `str` name | `u8`: 0 none, 1 found, then `bytes` secret |
| 3 `DELETE` | `str` name | `bool`: whether it was there |
| 4 `CLEAR` | nothing | nothing |
| 5 `SECURITY` | `u8` switches | `u8` readers, `u8` key |
| 6 `UNLOCK` | `u8` switches | nothing |

- `str`, `bytes` and `bool` are those of the plugin codec (`plugins/codec-vectors.txt`).
- **Switches:** bit 0 (`01`) is `app_only`, bit 1 (`02`) is `in_hardware`. `any_strength()` is `00`. Every other bit is unknown.
- **Readers:** 1 `ThisApp`, 2 `AnyProgramOfTheUser`. **Key:** 1 `StrongBox`, 2 `TrustedEnvironment`, 3 `SecureEnclave`, 4 `Tpm`, 5 `Software`, 6 `SignInPassword`, 7 `Unknown`, 8 `NotMade`. 0 is never given out.
- **There is no status byte.** A failure is a failed call with a code, as in the file picker, and no reply (the E7 plan's draft had both).
- **One get reads both strengths.** A store of `any_strength()` finds a secret whatever protects it, with one call, and the reply does not say which it was. An app that wants to know asks with `in_hardware()` and reads `TooWeak`, as `load` in section 5.8 does.
- **The largest message** stays 16,512 bytes: a put takes at most 16,458.

**The error codes,** each with a fixed sentence:

| | | | | | |
| --- | --- | --- | --- | --- | --- |
| 1 `BadName` | 2 `Empty` | 3 `TooLarge` | 4 `Full` | 5 `KeyLost` | 6 `Corrupt` |
| 7 `Unavailable` | 8 `Io` | 9 `NotSigned` | 10 `TooWeak` | 11 `NoHardware` | 12 `Locked` |
| 13 `Refused` | 14 `UnknownVersion` | 15 `Busy` | 16 `TimedOut` | 17 `Cancelled` | |

Code 14 has its place whatever is decided for Android. What the channel itself says maps by name: `TooLarge` (for a put alone; for any other call it is `Unavailable`), `Busy`, `Cancelled`, `TimedOut`, and `HostGone` to `Closed`. **Everything else is `Unavailable`:** no half, an unknown method, a message that does not decode on either side, an unknown code, and the host's code -1 for a half that panicked. A reply that does not decode is wiped, and it is never read as `None`.

**The order of the checks.** The first that fits decides.

| | On the app's side, before anything is sent | In the half |
| --- | --- | --- |
| `PUT` | the name, then `Empty` and `TooLarge` | 1. the message decodes whole; 2. the switches are known; 3. the name; 4. the secret's size; 5. `app_only`; 6. `in_hardware`; 7. what is there: `UnknownVersion`; 8. for a new name the count: `Full`; 9. the keeper's put |
| `GET` | the name | 1 to 3, 5 and 6 as above; then the keeper's get, which compares the strength of what it finds before it opens it (section 6.3, step 5); when it finds none, the keeper's `look`, and `Unavailable` when that finds a secret |
| `DELETE` | the name | 1 and 3; then the keeper |
| `CLEAR`, `SECURITY` | | 1; then the keeper |
| `UNLOCK` | | 1, 2, 5, 6; a second one is `Busy`; then the keeper |

A call behind one that still runs in the system and that nobody waits for any more is `Busy` after step 1. Behind one that somebody waits for it waits its turn. So a put with a bad name on Linux with `app_only` says `BadName`, and one that is right says `TooWeak`.

**The keeper,** the trait `SecretKeeper` that the Apple and the desktop half fill in. It answers with `ErrorCode`, and never sees a message.

| Method | What it says |
| --- | --- |
| `readers()` | `ThisApp` or `AnyProgramOfTheUser`; fixed for the half, asks the system nothing |
| `has_hardware()` | `Hardware::Here`, or `Hardware::CertainlyNone`, which is `NoHardware`. "Not ready" is `Unavailable`. Asked only for `in_hardware`. Apple `Here`, the simulator and Linux `CertainlyNone`, Windows by section 3.5 |
| `security(strength)` | the `KeyHolder` of section 5.3 alone. The engine takes the readers from `readers()`, so the two cannot disagree |
| `look(name)` | what a put would find: nothing, a secret, or one of an unknown version. It opens nothing |
| `count()` | how many names are kept, those of an unknown version too |
| `put(name, secret, strength)` | stores. It judges once more what only it can know: a file of an unknown version that came since, a key just made that is not good enough |
| `get(name, strength)` | the secret and what protects it, `KeptIn::Hardware` or `KeptIn::Software`; `TooWeak` as soon as it sees that the secret is kept in a weaker way |
| `delete(name)`, `clear()` | as section 5.1 |
| `unlock(strength, cancel)` | waits for the user; `cancel` is a flag and a hook, as the file picker's `PickCancel` |

- **`has_hardware` is asked and not `security`,** because `security` can say `Unknown` or `NotMade` on a PC whose chip is fine, and a put must go on there (section 3.5). The engine never works `NoHardware` out from a `KeyHolder`.
- **The engine decides about `app_only`** from `readers()`. A build for the simulator of an Apple system passes too; the compiler decides that (`target_abi = "sim"`), and no half can say it at run time.
- **`delete`, `clear` and `security`** never pass on `TooWeak` or `NoHardware`: a keeper's slip is `Unavailable`.
- **The engine compares again** what a get says it found, so that a keeper's slip gives `TooWeak` and not a secret. A secret of 0 or over 16,384 bytes from a keeper is `Corrupt`.

**Threads.** The half's concurrency is 1. The engine runs each call of the keeper on a thread of its own, `framebind-store-work`, and the host's thread waits for its end or for the call's `cancel`. That cancel comes when the app's 10 s are over and when the app cancels, so the engine needs no clock. The keeper's work goes on to its end and its result is wiped. A put that was cancelled, ran out of time or lost its app before the keeper's `put` began stores nothing. Until the work ends every call is `Busy`, so at most one such thread runs the keeper (`MAX_WORK_THREADS`, 1) beside `framebind-store-unlock`. `unlock` can run beside one other call, and the keeper allows for that.

**Two engines in one process.** On an iPhone the scene can end and come back while a call of the first engine still runs. So the engines over one type of keeper share their turns: the second one waits for a call of the first that is still wanted, and is `Busy` behind one that is not. A keeper that hangs blocks nobody. An `unlock` of one engine can run beside a call of the other, so a keeper's lock over what both use (the first-run rule of section 2.4) is a `static`.

**The answer goes out from the work's own thread,** which keeps the call's reply. The reply's flag says that the call was cancelled also when a half's `cancel` comes late. A panic in the keeper is caught and is `Unavailable`; a thread the system refuses is too. So the crate uses `framebind-text` for `drop_panic_payload`, as the notifications plugin does, beside `framebind-core` and `zeroize`.

**`cancel` and `close`** set the flag, run the hook of a waiting `unlock` and wake the host's thread. Neither waits for the keeper.

**The shared checks.** `platform::testing` (for tests, outside the version promise) runs one set of checks over each half's fake system: what protects a found secret, "none" only when nothing is there, `delete` and `clear` in every state, a cancel at each call to the system, two halves at once, and that the half hands `cancel` and `close` on.

**The Android half** has no engine and keeps the same order, the same numbers and the same `Busy`: its Keystore work runs on a thread of its own, and the bridge's thread waits for it or for the cancel.

**Limits that had no value:** `MAX_SERVICE_CALL_MS` 5,000 for one step on Linux's bus, past which the half answers `TimedOut`, since a put may have stored; `MAX_SEARCH_MATCHES` 1,024, four for each name, past which a search is `Corrupt`; `MAX_CHIP_LOCK_WAIT_MS` 5,000 (section 3.5). `CALL_DEADLINE_MS` is 10,000, and `unlock` has none.

### 5.10 Android: what the Keystore throws, and what it becomes

Read on 2026-12-27 in the sources of Android 16 (`sources/android-36`, below `android/security/`), task E7-0's items 1 to 4. A line number is that of the file named.

| Step | What is thrown | Where | Answer |
| --- | --- | --- | --- |
| `KeyStore.getKey` | nothing; it gives `null` for a missing key | `keystore2/AndroidKeyStoreProvider.java:408` | a get: `KeyLost`; a put makes the key |
| | `UnrecoverableKeyException`, for every other failure and for an invalidated key | `:410-417`, `keystore2/AndroidKeyStoreSpi.java:126-136` | `Unavailable` |
| | `IllegalStateException`: no Keystore service | `KeyStore2.java:154` | `Unavailable` |
| Making the key | `ProviderException` with the cause inside; `StrongBoxUnavailableException` is one of them and is not reached without StrongBox | `keystore2/AndroidKeyStoreKeyGeneratorSpi.java:408-416` | `Unavailable` |
| `Cipher.init` | `KeyPermanentlyInvalidatedException`: the key went since it was looked up, or was invalidated | `keystore2/KeyStoreCryptoOperationUtils.java:117-120` | a get: `KeyLost`; a put: `Unavailable`, and the next one makes a key |
| | `UserNotAuthenticatedException`: the Keystore says "locked" or "not initialized" | `:121-125` | `Locked` |
| | any other `InvalidKeyException`; `InvalidAlgorithmParameterException` | `:126`, `:139-142` | `Unavailable` |
| | `BackendBusyException`, a `ProviderException`. By default an app never sees it: the Keystore waits 20 to 100 ms and tries again, with no end | `KeyStoreSecurityLevel.java:102-119`, `KeyStore2.java:89-91` | `Unavailable`; else the call's 10 s |
| `updateAAD` | nothing of the Keystore's: the failure is kept and comes out of `doFinal` | `keystore2/AndroidKeyStoreCipherSpiBase.java:533-559` | |
| `doFinal` | `AEADBadTagException` | `:631` | `Corrupt` |
| | `IllegalBlockSizeException`, with the failure inside | `:610-613`, `:634` | by its cause: the two rows of `Cipher.init` above, else `Unavailable` |
| | `BadPaddingException` that is no bad tag | `:629` | `Unavailable` |
| anywhere | any other exception | | `Unavailable` |

- **"Before the first unlock" is not the Keystore's to say.** Its service locks a key before the first unlock only when the key asks for the user or for an unlocked phone [77], and ours does neither (E7 Q2, Q3). So the half asks `UserManager.isUserUnlocked()` (API 24) before each call, and `false` is `Locked`. The app's folder is closed at that time as well. Our apps do not start before the first unlock, so this is a guard. Not tried on a phone.
- **The key's level:** `KeyInfo.getSecurityLevel` and the `SECURITY_LEVEL_*` constants are there from API 31 (`platforms/android-36/data/api-versions.xml:58010`, `:58073-58077`). On API 30 the half reads `isInsideSecureHardware` (`:58014`): `TrustedEnvironment` or `Software`. `SECURITY_LEVEL_UNKNOWN_SECURE` means at least a trusted environment (`keystore/KeyProperties.java`), so it is `TrustedEnvironment` and passes for hardware; `SECURITY_LEVEL_UNKNOWN` is `Unknown` and does not. If the level of a key just made cannot be read, the key is deleted and the answer is `Unavailable`.
- **In a JVM test** there is no such provider: `KeyStore.getInstance` throws `KeyStoreException` when no provider has the type, and the JDK 17's `AES/GCM/NoPadding` makes a random IV of 12 bytes when it gets none [78]. Both are read in the JDK's source. SS-6's first test runs them.
- **After an uninstall and after "clear data"** the package manager has the Keystore delete the app's keys [33]. On an uninstall this happens in the background, a moment later. A put right after a reinstall could meet the old key; it then makes a file under a key that goes. This is read from the code and not seen; SS-17 looks.
- **API 30** has the older Keystore service. Its table for `Cipher.init` was read and gives the same class for "locked" [77]; the others were not compared.

## 6. Who encrypts, and the formats

### 6.1 Overview

| Platform | Who encrypts | Format of ours |
| --- | --- | --- |
| Android | the Keystore, AES-256-GCM | as approved: version 1, key id 1, the Keystore's 12-byte IV, ciphertext and tag; the name in the associated data |
| Apple | the system | none |
| Linux | the service | none |
| Windows, basic | DPAPI | section 6.2 |
| Windows, basic plus the chip | AES-256-GCM of CNG, its key wrapped by the TPM, and DPAPI around both | section 6.3 |

**No cipher crate is needed.** The lock file holds none (`Cargo.lock`, searched 2026-12-26 for AES-GCM, ChaCha20-Poly1305, `ring`, `aws-lc-rs` and SHA-2). This is why the Secret portal waits. On Windows the system's own CNG does the work, for DPAPI, the digest and the chip.

**The wire** gains two things over the approved draft, which was never built: a byte of switches in each put, get, `SECURITY` and `UNLOCK`, and the method `UNLOCK`. The reply to `SECURITY` has two bytes behind its version. Section 5.9 has every number. The strict decoder and its fuzz target stay.

### 6.2 The Windows file, version 1, byte by byte: kind `01`, basic

**Approved by the maintainer on 2026-12-27.** (Q7, second part). A second reader (task SS-0B) checked the bytes on 2026-12-26 and rebuilt the example. **The changes of 2026-12-27 move no byte of this kind;** the example below was worked out again, twice, and is the same. One answer changed: an unknown version or kind is `UnknownVersion`, no longer `Corrupt`.

**Names used here.** `A` is the app's id in lower case, ASCII, 1 to 247 bytes. `N` is the secret's name, 1 to 64 bytes. `S` is the secret, 1 to 16,384 bytes. `u16` and `u32` are unsigned numbers of 2 and 4 bytes, the lowest byte first. Texts have no ending zero.

**Where:** `%LOCALAPPDATA%\<folder>\secure-store\s-<N>.blob`. `<folder>` is `A`, or `_` and `A` when the part of `A` before its first dot is a name that Windows reserves (`con`, `prn`, `aux`, `nul`, `com0` to `com9`, `lpt0` to `lpt9`). Windows reserves these also when an ending follows: "NUL.tar.gz" is "equivalent to NUL" [42], so `com1.example.app` is one of them. An id never starts with `_`, so two ids cannot meet. The prefix `s-` does the same for a secret named `nul`.

**The file:**

| Offset | Length | Content |
| --- | --- | --- |
| 0 | 1 | format version: `01` |
| 1 | 1 | kind: `01` is DPAPI for the user; `02` is DPAPI and the security chip (section 6.3) |
| 2 | 4 | `u32`: the length `B` of what follows |
| 6 | `B` | the output of `CryptProtectData` |

Bytes 0 to 5 mean the same for every kind of version 1. What the `B` bytes hold is fixed here for kind `01` only; another kind defines its own.

**The first two bytes are judged first, whatever the file's size.** A version above `01`, or a kind of version `01` that the reader does not know, is `UnknownVersion`: a newer version of the app wrote the file. Nothing is guessed, and the file is kept (section 5.4). Version `00` and kind `00` are never given out, so they are `Corrupt`, as in the settings file.

For the versions and kinds it knows: the file ends at `6 + B` exactly. A shorter, longer or empty file is `Corrupt`, and one over 32,768 bytes is `Corrupt` and is not read. A put that would make such a file answers `Unavailable` and writes nothing. The length is there because no source says whether DPAPI notices bytes behind its data.

**What is encrypted (`P`):**

| Order | Length | Content |
| --- | --- | --- |
| 1 | 32 | `H`, the digest below |
| 2 | 2 | `u16`: length of `N` |
| 3 | length of `N` | `N` |
| 4 | 4 | `u32`: length of `S` |
| 5 | length of `S` | `S` |

`P` ends there exactly. An inner length that does not fit, another name than the one asked for, or a secret of 0 or over 16,384 bytes is `Corrupt`.

**The digest:** `H` = SHA-256 over these bytes, in this order: the 29 ASCII bytes `framebind.secure_store.digest`, `00`, the version `01`, the kind `01`, `u16` length of `A`, `A`, `u16` length of `N`, `N`, `u32` length of `S`, `S`.

**The entropy given to DPAPI:** the 22 ASCII bytes `framebind.secure_store`, `00`, `01`, `01`, `u16` length of `A`, `A`, `u16` length of `N`, `N`.

**One fixed vector.** `A` = `com.example.app`, `N` = `token`, `S` = the 16 bytes `00` to `0f`. Worked out with Python's `hashlib` on 2026-12-26:

```text
entropy (49 bytes)
6672616d6562696e642e7365637572655f73746f72650001010f00636f6d2e6578616d706c652e6170700500746f6b656e

digest input (76 bytes)
6672616d6562696e642e7365637572655f73746f72652e6469676573740001010f00636f6d2e6578616d706c652e61707005
00746f6b656e10000000000102030405060708090a0b0c0d0e0f

H
c0a85e32ca46c65ac443e60bdd0b05f986c4e621c2144cef00db9e7ca7fd9d6d

P (59 bytes)
c0a85e32ca46c65ac443e60bdd0b05f986c4e621c2144cef00db9e7ca7fd9d6d0500746f6b656e1000000000010203040506
0708090a0b0c0d0e0f
```

The output of DPAPI is different at each call, so the vector ends at `P`.

**The call:** `CRYPTPROTECT_UI_FORBIDDEN`, no description (it would be stored beside the data), no `CRYPTPROTECT_LOCAL_MACHINE` (then any user of the PC could decrypt [14]). DPAPI makes its own random values.

**Why a digest, and why no key for it.** DPAPI has a keyed check of its own [14][19], but Microsoft writes that `CryptUnprotectData` "in some cases may succeed with corrupted output", and advises an integrity check in the app [32]. The digest finds that. It comes from Windows (`BCryptHash`), not from a new crate, and lies inside the encryption, so it shows nothing. A key of ours would have to lie where the same user's programs can read it, so it would add nothing. The digest proves no author: a program of the same user can write a valid file.

**Writing:** a new file `s-<N>.<process id>-<count>.tmp`, made with "must not exist" and opened with no sharing (`share_mode(0)`); a name that is taken moves on to the next count. It is synced, closed and renamed over the old one. If it is gone at the rename, the put writes it once more. The first call of a run removes temporary files that no process holds open.

### 6.3 Kind `02`: basic plus the security chip

**Approved by the maintainer on 2026-12-27.** Written on the same day. A second reader rebuilt the example from the words the same day, for both kinds, and every byte was equal (task SS-0C); its points are worked in (section 11.2). It is built only after a run on a real PC with a chip (task SS-0D). `A`, `N`, `S`, `u16`, the place and the name of the file, and the way it is written are those of section 6.2.

**The file:** the same six bytes and one output of DPAPI.

| Offset | Length | Content |
| --- | --- | --- |
| 0 | 1 | format version: `01` |
| 1 | 1 | kind: `02` |
| 2 | 4 | `u32`: the length `B` of what follows |
| 6 | `B` | the output of `CryptProtectData` over `P` |

The file ends at `6 + B` exactly, and the limit of 32,768 bytes is the same.

**What DPAPI encrypts** (`P`, this kind's own and not that of section 6.2):

| Offset in `P` | Length | Content |
| --- | --- | --- |
| 0 | 32 | `I`: SHA-256 of the modulus of the chip's public key, its 256 bytes with the highest first, as they stand at the end of a `BCRYPT_RSAPUBLIC_BLOB` [48] |
| 32 | 256 | `W`: `K`, its 32 raw bytes, encrypted with RSAES-OAEP (RFC 8017): SHA-256 as the hash and inside MGF1, the label empty. Always 256 bytes, the highest first, leading zeros kept, as `NCryptEncrypt` gives them |
| 288 | 12 | the nonce, random |
| 300 | length of `S`, 1 to 16,384 | `C`: `S` encrypted with AES-256-GCM under `K` |
| 300 + length of `S` | 16 | `T`: GCM's tag, whole |

`P` is 316 bytes longer than `S`, so 317 to 16,700 bytes. It has no length field: DPAPI gives its end, and the tag covers it.

**GCM's associated data:** the 27 ASCII bytes `framebind.secure_store.chip`, `00`, the version `01`, the kind `02`, `u16` length of `A`, `A`, `u16` length of `N`, `N`.

**The entropy given to DPAPI:** as in kind `01`, with the kind `02`: the 22 ASCII bytes `framebind.secure_store`, `00`, `01`, `02`, `u16` length of `A`, `A`, `u16` length of `N`, `N`.

**Random bytes:** `K` and the nonce come from `BCryptGenRandom` with the system's generator, new for every write. A `K` encrypts one message only.

**Reading, in this order; the first line that fits decides.** The table is for both kinds; what is marked `02` is for that kind.

| Step | What is found | Answer |
| --- | --- | --- |
| 1. The store's demand (section 5.4) | `app_only()` | `TooWeak`, before a file is read |
| | `in_hardware()`, and certainly no chip (section 3.5) | `NoHardware`, before a file is read |
| 2. The file | there is none of this name | `None` |
| 3. The first two bytes | an unknown version or kind | `UnknownVersion` |
| | `00` in one of them | `Corrupt` |
| 4. The size and `B` | as section 6.2 | `Corrupt` |
| 5. The kind | `01`, and the store has `in_hardware()` | `TooWeak` |
| 6. DPAPI opens the outside | 13, 87 | `Corrupt` |
| | 0x8009000B | `KeyLost` |
| | any other code | `Unavailable` |
| 7. The inside | kind `01`: section 6.2; `02`: not 317 to 16,700 bytes | `Corrupt` |
| 8. `02`: the chip's key opens and passes the check | not found, dead, or failing the check | `KeyLost` |
| | anything else (section 3.5) | `Unavailable` |
| 9. `02`: `I` is the digest of that key | another key | `KeyLost` |
| 10. `02`: the chip unwraps `W` | it fails; then a fresh value is wrapped and unwrapped, **and that works** | `Corrupt`: the key is fine and the file is not |
| | it fails, and so does the fresh value | by the list of section 3.5: `KeyLost` or `Unavailable` |
| 11. `02`: `K` has 32 bytes | it has not | `Corrupt` |
| 12. `02`: GCM's tag fits (`STATUS_AUTH_TAG_MISMATCH` [48]) | it does not | `Corrupt`, and the output is wiped |
| | any other code | `Unavailable` |

Before steps 8 and 9 answer `KeyLost`, the file is read once more; if it changed or is gone, the reading starts again at step 2, once.

**One kind cannot pass for the other.** With the kind byte changed, DPAPI gets another entropy. If it opened all the same, kind `01` would miss its digest and kind `02` its tag. A program of the user can always write a **new** file of kind `01` in the place of one of kind `02`: a store with `in_hardware()` answers `TooWeak` to it. A store of `any_strength()` takes it, as it takes any (section 8.2).

**One fixed vector** for all that does not depend on the chip and on DPAPI. `A` = `com.example.app`, `N` = `token`, `S` = `00` to `0f`, `K` = `20` to `3f`, nonce = `40` to `4b`. A chip makes its own modulus, and `W` is different each time, so the vector has stand-ins: a modulus of 256 bytes `c3` and a `W` of 256 bytes `77`.

```text
entropy (49 bytes)
6672616d6562696e642e7365637572655f73746f72650001020f00636f6d2e6578616d706c652e6170700500746f6b656e

associated data (54 bytes)
6672616d6562696e642e7365637572655f73746f72652e636869700001020f00636f6d2e6578616d706c652e617070050074
6f6b656e

I
b7b8fedbb6a5d03d34786c8bb183943dcc7e1031757bbbe3f1c7e87c6b4baf79

C
c255bf825473c30c5a3b5a2389475f7d

T
f1276afe05716ed99b8d71e8ba566176

P (332 bytes): I, 256 times 77, then
404142434445464748494a4bc255bf825473c30c5a3b5a2389475f7df1276afe05716ed99b8d71e8ba566176

SHA-256 of P
4fb7661e76c530e37e98d66dcdab5083c82ad37525d2b0865024ea759cb0180d

the key's name in the chip
framebind.secure_store.8a464e05bf037af2432200c8687455fcd1e0a804d69c8a30d29da59f584ac77f
```

Worked out on 2026-12-27 with this script, in Bun and in Node, and a second time with an AES-GCM written from the standards in Python, which was checked against the published test values first. All three agree.

```js
import { createCipheriv, createHash } from "node:crypto";
const text = (s) => Buffer.from(s, "ascii");
const u16 = (n) => Buffer.from([n & 255, n >> 8]);
const run = (from, count) => Buffer.from(Array.from({ length: count }, (_, i) => from + i));
const sha256 = (b) => createHash("sha256").update(b).digest();
const A = text("com.example.app"), N = text("token"), S = run(0x00, 16);
const context = (label) => Buffer.concat(
  [text(label), Buffer.from([0, 1, 2]), u16(A.length), A, u16(N.length), N]);
const entropy = context("framebind.secure_store");
const aad = context("framebind.secure_store.chip");
const K = run(0x20, 32), nonce = run(0x40, 12);
// Stand-ins: a real chip makes the modulus, and W is different at each write.
const modulus = Buffer.alloc(256, 0xc3), W = Buffer.alloc(256, 0x77);
const gcm = createCipheriv("aes-256-gcm", K, nonce).setAAD(aad);
const C = Buffer.concat([gcm.update(S), gcm.final()]), T = gcm.getAuthTag();
const I = sha256(modulus), P = Buffer.concat([I, W, nonce, C, T]);
for (const [name, b] of Object.entries({ entropy, aad, I, C, T, P, "sha256(P)": sha256(P) }))
  console.log(name, b.length, b.toString("hex"));
console.log("key name", "framebind.secure_store." + sha256(A).toString("hex"));
```

## 7. Settings and the app's folders

**One crate everywhere.** `framebind-settings` is Rust and `std::fs`, as the E7 plan has it: tasks E7-1 and E7-2, format version 1, one save at a time off the UI thread, `flush`. Its questions 8 to 10 were still open; the answer to Q8 closes them. It needs `app_folders()`, which only the Android host fills today.

**A leftover temporary file never stops a later save.** Each save writes a file with a fresh name (`<name>.settings.<process id>-<random>-<count>.tmp`, "must not exist") and renames it. A fixed name would either fail for ever after a kill, or let two processes write into one file; the random part is there because two sandboxes can have the same process id. Opening the settings removes the temporary files of other processes, never those of its own. If that takes away another process's file while it is written, that process's rename fails, and it saves once more.

**The file starts with a marker** (corrected on 2026-12-27, after the code review): the bytes `46 42 53` ("FBS"), then the version `01`, then the count and the entries. No marker, or version 0, is `Corrupt`; the marker and a version above 1 is `UnknownVersion`, whatever the file's size. A version 1 file over 65,536 bytes is `Corrupt`. The value types and the four limits belong to version 1: a new type or a higher limit needs a new version, and a writer uses the lowest version that holds the content.

**One state for each file in a process.** Android recreates the activity while an old save runs, so a second open shares the settings of the first. A failed save is tried again after 100 ms and 500 ms. **Known gap:** a change made while the app closes can be lost, since no host tells the app of its end in time.

**The host fills the folders, from Rust, before the app is built.** Folders that the app's own code gave (`with_host_values`) win.

| | `files()` | `no_backup()` | `cache()` |
| --- | --- | --- | --- |
| Android (built) | `filesDir` | `noBackupFilesDir` | `cacheDir` |
| iPhone, Catalyst, Mac | `Library/Application Support/<bundle id>/files` | `Library/Application Support/<bundle id>/no_backup`, marked `NSURLIsExcludedFromBackupKey` at each start | `Library/Caches/<bundle id>` |
| Linux | `$XDG_DATA_HOME/<app id>/files` | `$XDG_STATE_HOME/<app id>` | `$XDG_CACHE_HOME/<app id>` |
| Windows | `%LOCALAPPDATA%\<folder>\files` | `%LOCALAPPDATA%\<folder>\no_backup` | `%LOCALAPPDATA%\<folder>\cache` |

- **Apple:** Application Support is in the phone's backup and Caches is not; Apple asks for a folder named after the bundle id [34]. Whether Time Machine honours the exclusion mark is unverified.
- **Linux:** the defaults are `~/.local/share`, `~/.local/state` and `~/.cache`; a relative value of a variable is ignored; a missing folder is made with mode 0700 [36]. The files have a folder of their own beside the program's `assets`, as on Windows, so an app that erases them keeps its pictures (changed on 2026-12-27, after the review). The three folders are refused when their real places are one, or one lies inside another: an app that empties its cache would lose its files. **Linux has no folder that backups leave out.** The docs of `no_backup()` say so.
- **Windows:** the folder comes from `SHGetKnownFolderPath(FOLDERID_LocalAppData)` [21]. We read no variable, but Windows follows the program's `USERPROFILE` for that call (section 11.12), so whoever starts the program chooses the folder. `<folder>` follows section 6.2's rule for reserved names. Nothing goes to the roaming folder. The access list is the one the folder inherits (unverified, read by the task).
- **Permissions:** on Unix systems the host makes its folders with 0700 and settings files with 0600. A folder of ours that belongs to another user, that everyone can write, or that is a symbolic link, is refused: then the app has no folders. A program that runs as root gets folders only where everything above them is root's, so that it leaves none in a user's home.
- **No app id, no folders** on Windows and Linux: `app_folders()` is `None`, one log line `limit=folders` says so, and `Settings::open` answers `NoFolders`. An app from `framebind create` has an id.

**The rule against secrets.** The crate cannot tell a password from a colour. The rule stands in the first line of the crate's docs, in the guide and in the README, and the type has no way to take a `Secret`. `Debug` prints counts.

## 8. Threat model

"The app" is any code in the app's process, the libraries it links included. "Same user" is another program that runs as the user, without administrator rights.

### 8.1 By platform

| Attacker | Android | iPhone | Mac with a profile | Windows | Linux |
| --- | --- | --- | --- | --- | --- |
| Another app or same-user program reads the store | protected | protected | protected | **not protected** | **not protected** while unlocked |
| **The same program stores a value of its own under our name** | protected | protected | protected | **not protected** | **not protected** while unlocked |
| The same program deletes the secrets, or the key they hang on | protected | protected | protected | **not protected**: it can delete the files and the chip's key, with either protection | **not protected** while unlocked |
| The same program reads the app's memory, or puts code into it | protected | protected | the hardened runtime is made to stop it [35]; a debug build with `get-task-allow` is open | **not protected** in general: the process's access list decides [37] | memory: `ptrace_scope` 1 stops programs that are not its parent [43]; code: **not protected** (`LD_PRELOAD`, a changed `.desktop` file) |
| Malware in the user's session records keys or the screen | out of scope | out of scope | macOS asks for permissions | **not protected** | **not protected** on X11; Wayland narrows it |
| Root or an administrator | not protected: can use the key | not protected on a broken phone | not protected | not protected | not protected |
| **An administrator of the domain** | | | | **not protected**: the domain's backup key opens the user's master keys [19]. With the chip a copy is protected; on the running PC nothing is | |
| Stolen, switched off | protected by the phone's encryption and lock code | protected | protected with FileVault; without it the Secure Enclave still holds the keys [6] | as strong as the sign-in password; **not at all** with an empty one or with automatic sign-in; BitLocker adds to it. The chip protects the disk alone, not the whole PC, and not what the page file, the hibernation file or a crash dump holds | as strong as the keyring's password; **not at all** when it is empty; full disk encryption adds to it |
| Stolen, on, locked | **not protected** against a tool that runs code as the app after the first unlock (approved, E7 Q3) | protected by the class "when unlocked" | probably readable (section 2.3) | **not protected** against code in the session | **not protected** against code in the session |
| A backup read by someone else | nothing in it | usable on the same device only | as iPhone (unverified for Time Machine) | as strong as the password, **also for secrets that were cleared since**; with the chip nothing is readable on another PC | as strong as the keyring's password, **the same** |
| Someone changes or swaps a stored file | seen (`Corrupt`) | damaged reads `None` | damaged reads `None` | a swap does not open; a changed file does not open or gives the same secret (section 11.12); a same-user program can write a valid one | a same-user program can write one |
| Someone puts back an old value | **not seen** | not seen | not seen | not seen | not seen |

### 8.2 What `get` returns on Windows and Linux is untrusted input

Another program of the user can plant a value there, under either protection on Windows: the chip does not show who wrote a file (section 3.4). If a vault encrypts new data under a key it read from the store, and that key was planted, the planter can read the data. So the docs say:

1. Check the length and the form of what `get` returns, as for any input from outside.
2. **Check a key against the account before encrypting with it:** decrypt something that is known to belong to the account, or compare with a check value that the user's password protects. If it does not fit, use nothing and ask for the password.
3. Do the same for a token's address or a server name: never take it from the store.

`app_only()` avoids the question, since it reads nothing there. What a vault should keep there at all is in section 5.8.

### 8.3 A debugger and debug builds

A debug build of an app can be read by a debugger on every platform. On Android `run-as` reaches the files of a debuggable build. The docs say: a debug build holds test secrets only.

### 8.4 Memory while in use

**Wiped by name in our code:** the caller's bytes copied for the call, the message, the reply and `Secret`; on Windows the whole `P`, the digest's input and the output of `CryptUnprotectData` before `LocalFree`, as Microsoft advises [32]; with the chip also `K` in every buffer of ours (made, unwrapped for the trial, unwrapped for a read), and the output of `BCryptDecrypt` when the tag is wrong; on Apple the buffer that a `CFData` borrows for a put.

**The framework's allocator helps, and does not replace a wipe.** Every app's `app!` line installs `ZeroOnFree` ([D-SEC-09](../decisions.md#d-sec-09)), which zeroes each block of Rust memory when it is freed.

| It covers | It does not cover |
| --- | --- |
| copies in Rust crates we do not control, such as `zbus`'s message buffers, once they are freed | a block still in use, or never freed because the process was killed |
| the old block when a buffer grows | copies on the stack and in registers |
| | memory of the system's own allocators: `CFData`, `LocalAlloc`, Java, Swift |
| | an app that turned it off (`zero_on_free = off`) |

So each secret buffer still wipes itself (rule 8), as soon as it is used and not when some owner drops it.

**Not wiped, recorded:** the `CFData` that the keychain returns, the copy of a put that Apple's Security framework encodes in the app's process and frees as it is (`OSX/sec/Security/SecuritydXPC.c:332` to `:347` at the tag of source 69), and what Apple's keychain process keeps; the bus daemon's and the keyring's copies; the LSA process on Windows; CNG's own object for `K` until `BCryptDestroyKey` (U10); `K` on its way from a separate chip to the processor (whether Windows encrypts it there is unverified, and it takes someone who opens the running PC); Android's list of the E7 plan. A `Secret` can reach swap or a crash report. Secrets that an app keeps in its own state are the app's.

### 8.5 Logs

Nothing of a name, a value, a path or a system message is logged. An error crosses as a number with a fixed text. The host may write one line without data, `limit=folders`. The halves write none.

### 8.6 What never happens

1. A secret in a plain file because no store was there.
2. A secret in a weaker store than the developer named, except in a simulator build (section 2.5).
3. A key made by a `get`.
4. A secret erased by our code because of an error. One rule erases on purpose: the first call of a new install on an iPhone (section 2.4). Apple's keychain itself deletes an item it cannot decode [38]. On Windows a dead key in the chip is replaced only when no file hangs on it; section 3.5 has the one table on this.

## 9. Comparison with a direct call (rule 17)

A platform service gets "a test against a direct native call" ([D-SCOPE-28](../decisions.md#d-scope-28) (3)). For each platform a small direct program stores and reads the same bytes with the system's own call: `Cipher` over the Keystore, `SecItem` in Swift, `CryptProtectData`, the Secret Service. Each side reads what the other wrote, where the format is the system's (Apple, Linux). On Windows the direct call opens our file with the documented entropy, and for the chip with the key's documented name and `NCryptDecrypt`. Times for 32 bytes and 16 KiB, 10 runs each, are recorded beside the direct call's.

## 10. Biometrics, and room for more

Not in 0.1.0, as decided before. What is ready so that they come with no format break:

- **Android:** the key-id byte; a second key bound to `BiometricPrompt` is id 2.
- **Windows:** the kind byte. Section 5.4 already checks the kind of the file it finds. Windows Hello is section 10.1.
- **Apple:** an item's access control (`SecAccessControl` [11]) is a property of the item. A stricter item is a new item under the same name.
- **Linux:** none planned. The Secret portal would have a file format of its own.
- **The API:** `#[non_exhaustive]` enums, free switch bits, another method beside `in_hardware()`, and `unlock`, which already waits for a person.
- **The login keychain** would come as a third value of `Readers`.

### 10.1 Windows Hello, proposed for right after 0.1.0

With it the user confirms each read by face, finger or PIN. It is proposed together with fingerprint and face unlock on phones and Macs, in one design of its own, and is not in 0.1.0 (the maintainer, 2026-12-27).

**What is known.** An app asks through `KeyCredentialManager`; a signature is made after the PIN or the biometric check [63]. The key can also be made by software on a PC without a TPM, and a reset of the PIN removes the keys [63]. Bitwarden's app has a layer of this sort since its mistake [62]. A call that derives a secret instead of signing (`RequestDeriveSharedSecretAsync`) is in the class's list with no description [63]. Microsoft writes that an app "can never use the keys from another application" [63]; whether that holds for a program that is not a packaged app is unverified, and decides whether `Readers` could say more than today.

**What stays open for it, in the format:** kind `03` in byte 1, with content of its own behind the same six bytes, and DPAPI outside with the kind in its entropy. Neither kind `01` nor `02` changes. Its key takes a name of its own (section 3.5), and a version without kind `03` answers `UnknownVersion` and leaves the file alone.

**In the API:**

- A third switch beside `in_hardware()`, for example `.confirmed_by_user()`, in a free bit. An older half answers `TooWeak` to a switch it does not know.
- "Put, get and the others ask the user nothing" and the 10 s are rules of a store **without** that switch, and the docs say it in these words from the start. With it, a get waits for the person, as `unlock` does today, on `unlock`'s thread.
- `Refused` for "the user said no" and `KeyLost` for "the PIN was reset" exist. The error, `KeyHolder` and `Readers` are `#[non_exhaustive]`.
- `clear` and `delete` do not look at the kind, so they remove the files of a later version too.

## 11. What this design changes in earlier records

- **Two approved Android behaviours change** (E7 plan, answered 2026-12-15):
  1. *Question 14:* the store refused nothing and `key_security()` only reported. Now `in_hardware()` refuses a software key, and a key that was just made and is too weak is deleted. `key_security()` becomes `security()`, and "no key yet" is `NotMade` instead of `None`.
  2. *Question 5:* a store that cannot be used before the first unlock answered `Unavailable`. Now it answers `Locked` (how: section 5.10).
- The approved Android key, cipher, blob, file names and folder do not change.
- New on the wire: the switches and `UNLOCK`. New errors: `NotSigned`, `TooWeak`, `NoHardware`, `UnknownVersion`, `Locked`, `Refused`.
- [D-DESKTOP-06](../decisions.md#d-desktop-06): the Secret portal moves behind 0.1.0 (Q3). On Windows the TPM is a choice of the developer beside DPAPI, not the first choice with DPAPI as a silent fallback (2026-12-27).
- `docs/security.md`: "The framework has no encryption and no key storage" is no longer true.
- `framebind-portal`: `connect` tells the desktop portal the app's id and may start the portal. The secure store does not need the portal, so the crate gains a connection without that step.

### 11.1 What changed on 2026-12-27, and why

The maintainer decided that on Windows the developer chooses between basic protection and basic plus the security chip, and that both belong to 0.1.0. Before that the chip was to come after 0.1.0 (Q2).

- **New:** sections 3.4 to 3.7, 5.8, 6.3 and 10.1; the value `Tpm` of `KeyHolder`; the error `NoHardware`; the switches in `security`'s request.
- **Changed:** `in_hardware()` on a device without hardware answers `NoHardware`, not `TooWeak`. The reason: "there is none here" and "this one secret is kept in a weaker way" need different code in an app. On Android this renames an answer that was never built.
- **Corrected:** the statement that the chip needs a cipher crate. CNG has what is needed.
- **Not changed:** every byte of kind `01`, the names of the constructors, the five platforms' stores, and that no protection on Windows keeps other programs of the user out.

### 11.2 What the second reader changed (2026-12-27)

The bytes of both kinds were rebuilt from the words and are equal. **No byte moved.** Changed around them:

- **Said exactly:** how `W` is made; that the key's name belongs to kind `02` alone; which files hang on the key.
- **`NoHardware` only when it is certain.** Windows' service for the TPM is asked first. "Not ready" is `Unavailable`. Weak Infineon chips and TPM 1.2 count as no chip.
- **Dead only by a closed list,** and one table (section 3.5) for everything that may be deleted or replaced.
- **A planted key** is found by the attributes `fixedTPM` and `fixedParent`. The earlier fallback, to ask for the private part, would have missed a key that was imported as not exportable.
- **`UnknownVersion`** instead of `Corrupt` for an unknown version or kind, for kind `01` too. Added here: a put does not replace such a file, since that would lose the newer secret to an older app.
- **Reading:** "no file" and "kept the basic way" are in the table, and a failed unwrap is told apart from a dead key by a fresh value.
- **The example** no longer fails for good after the chip was cleared, and moves basic secrets at each start.
- **One departure from the reader:** `Tbsi_GetDeviceInfo` can say "version unknown" (0). That is no certain "no chip", so it is `Unavailable`, by the reader's own reason.

### 11.3 What the desk checks changed (2026-12-27)

Task SS-0. **No byte of the Windows formats moved.** They were approved later the same day.

- **New:** sections 4.4 (the real keyrings in a test), 5.9 (every number, the order of the checks, the keeper, the threads) and 5.10 (Android's exceptions).
- **Corrected:** a store is made on the UI thread, and the example of section 5.8 with it: as it stood it would have stopped with a panic on its worker thread. `unlock` carries the switches too, since it has to know whether to make the chip's key. `NoHardware` comes from a question of its own and not from `security`. The wait for `chip.lock` is shorter than the call.
- **Settled:** what a message that is not understood becomes (`Unavailable`), and what `security` does with a switch it does not know.
- **Sources found:** a password reset on a local account and in a domain. **Not found:** the same for a Microsoft account; anything newer from Apple.
- **Android before the first unlock:** the Keystore does not refuse a key like ours, so the half asks the system.
- **Checked:** the `-apple` crates pass `cargo clippy` on the Linux machine, for `aarch64-apple-ios` and `aarch64-apple-darwin` (tried with `framebind-plugin-connectivity-apple`). It is a check of types and lints; nothing is linked or run there.

### 11.4 What the review of the Rust half changed (2026-12-27)

The wire did not change. In sections 5.6, 5.8 and 5.9:

- A half can no longer let `app_only()` pass, nor say who reads its store in two places. `has_hardware` and what a get found are enums.
- A "none" is said only when a second question agrees.
- Engines over one type of keeper take turns in the whole process.
- A put that nobody waits for any more stores nothing once that is known before the keeper's `put`.
- The example deletes only what the app can get again, and holds a lock through `save` and `load`. The docs' second example uses no key that it could not check, also at a first start.
- `platform::testing` is new: one set of checks for every half.

### 11.5 What building the Apple half changed (2026-12-27)

Task SS-9. In section 2:

- **No `kSecMatchLimit` in a delete** (section 2.2). With it the first-run rule would have been refused on every iPhone, and with it every call. Read in Apple's source [79] and seen in the simulator of iOS 26.5, whose keychain refuses such a delete.
- **On a Mac an app with no access hears "not found" from a search,** and `errSecMissingEntitlement` from an add, an update and a delete alone. Seen on macOS with a program that is signed ad hoc; the source has the reason: a Mac gives every program the read-only group of smart cards [79]. Taken as it is, a `get` would answer `None`, which an app reads as a lost secret. So each search that finds nothing is followed by an update of an item that never is (its name has a space), and its answer decides.
- **`unlock` can say `Ok` on a locked iPhone.** It asks whether the keychain answers the app, and opens no secret to find out. A `get` then says `Locked`.
- **The calls to the keychain run one at a time in the process.** On macOS Apple says not to make them from several threads at once [80], and an `unlock` can run beside a call.
- **An app that keeps Application Support out of the phone's backup** loses its secrets when the phone is restored from one: the marker is missing then. The crate's docs say so, beside "an app that empties that folder".
- **An app group gives an ad-hoc signed Mac app no keychain** [79]. Seen on macOS 26.6.2: the same answers as with no group.
- **`Io`** is the answer for a marker that cannot be read or written, and for `errSecDiskFull` and `errSecIO`.

### 11.6 What the review of the Apple half changed (2026-12-27)

This stands above section 2.4 where the two differ:

- **No first-run rule for an iPhone app on a Mac.** A Mac's user has one data protection keychain, the app's Mac build and its iPhone app have the same access group and service, and the iPhone app's container has no marker: its first start would have erased the Mac app's secrets. The rule asks `NSProcessInfo.isiOSAppOnMac` where it is made. The two apps share their items, `clear` too.
- **Each put looks for the marker first,** and makes it again, with no erase, when the app has emptied its folder.
- **The folder's own name is synced too,** in its parent. The marker holds a few bytes that nothing reads, so that no backup leaves an empty file out.
- **A file system that says it cannot sync** gets a note in the keychain, under a service of its own, before the first put; a first run that finds the note erases nothing. To refuse every put there would make the store useless for ever, and to answer `Ok` would let the next start erase the secret after a power cut. The price is that a new install there finds the old secrets. An iPhone's APFS can sync, so this is for a simulator on a network home and for what is not known.
- **More ways to lose the marker:** the user turned the app off in iCloud Backup; a restore that did not bring the app's data.
- **The first "yes" to the question about access is remembered** for the process.
- **The default access group** is the first entry of `keychain-access-groups`: a shared one lets the team's other apps read while `security()` says `ThisApp`, and one that a later version no longer has makes its items read `None`.
- **A full disk is `Unavailable`:** the keychain says `errSecNotAvailable` for it (`OSX/sec/Security/SecItem.m:138`).

### 11.7 What building the Linux half changed (2026-12-27)

Task SS-7. In sections 4 and 5; the wire did not change. Read in the sources of KeePassXC 2.7.10, KWallet 6.13.0 and GNOME Keyring 48.0, and tried over a fake service. No real keyring had run then; all three have since (the plan's note on SS-7).

- **A delete can need a prompt too** (section 4.2). Without it `delete`, `clear` and the clean-up of a put would never have worked with KeePassXC.
- **A put writes over what is there with `SetSecret`,** and calls `CreateItem` for a new name only. `CreateItem` works in one collection, so it would have made a second item beside one in another collection, and could not have replaced one while the default collection is locked. The older items go by what the put found before its write, so a clock that was set back leaves no old value as the newest. After a clean-up it looks again, and stores once more if a program beside it deleted its item.
- **The connection is one for the process,** as the engines' turns are, and not one for each half: a second half finds what the first one's `unlock` opened. It has no match rule at rest, and no thread reads it then. `dbus-daemon` kept it through 5,000 signals sent to it meanwhile (a test). A connection that is lost, or a service that came back, is found by the next call, which begins once more within itself.
- **An error for a call to a program that left comes from the bus,** not from that program. The check of an answer's sender takes the bus's errors, and no other answer of its.
- **A put whose service was lost after it got the secret** answers `Unavailable` when the second try fails, also where that try found the keyring locked: `Locked` would promise that the old secret is still there.
- **A wrong answer about the service** (its session, its collections) is `Unavailable`; one about an item is `Corrupt`.
- **One question to the keyring has 15 s in all,** `unlock` excepted. A service that answers each of many steps slowly would hold back every later call. A put asks three (what is there, how many, to store), and the engine passes no time from one to the next, so a put can hold back later calls for longer than 15 s.
- **KWallet gives no bytes for an item of a wallet that closed meanwhile.** An empty value is `Locked` when a collection is locked by then, else `Corrupt`.
- **KeePassXC keeps old values:** a deleted entry goes to the recycle bin, when the database has one, and an entry has a history. The crate's docs say so.

### 11.8 What the review of the Linux half changed (2026-12-27)

The review read the same sources and found the fakes kinder than the programs. They now do what is below, and no real keyring had run yet. This stands above sections 4.2 and 5.5.

- **"Nothing" is said only when the collections are open behind the search too.** A database that locks, or whose tab is closed, between the two would have given a false `None`.
- **No default collection hides what was there.** GNOME Keyring always shows the collection `session`, in memory, and does not show a file that it cannot read. So "no collection" never held there. With no match and no default collection the answer is `Locked`, for `get` and `delete`; `clear` answers it after it deleted what is there.
- **A write and a delete count only when their collection is open behind them.** KWallet answers both with success on a wallet that closed. A put is `Unavailable` then, a delete `Locked`.
- **A put that finds nothing behind its write stores again.** Two puts over a double, with a clock that was set back, could both answer `Ok` and leave nothing.
- **`unlock` asks for one collection at a time.** KeePassXC shows the window of one database alone, and a prompt for two never ends. One cancel ends the whole `unlock`; it is looked at right before each window, and a prompt that did not answer in time is dismissed.
- **`Dismiss` closes no window in KeePassXC or KWallet.** The prompt says that it ended, the window stays, and a late "yes" to a deletion still deletes the item, with whatever was written over it since. So the process remembers each item with such a window. A later put makes a new item with `replace = false` and leaves the old one alone, also in its clean-up, which would only open a second window. The window of an earlier run is not known. To make a new item at every put was judged and left: each put would then delete an old item, and KeePassXC as installed asks the user for each deletion.
- **An item without a secret** is left when KeePassXC ends a new item half way. It has no bytes and the type `text/plain`; ours are always `application/octet-stream`. A `get` takes it for none, and the process remembers it, so that the engine's second question agrees. It is not deleted: that would show a window right after the user said no. No bytes under our own type stay `Corrupt`.
- **The label is `<name> (<app id>)`.** KWallet reads one that ends in `__<digits>_` as a numbered copy.
- **A service that does not come up is `Unavailable`,** not `TimedOut`.
- **What `None` means** is in the crate's docs: the keyring that answers now shows nothing. A database that is not open in a tab, a group that is not shown, another keyring program than the one that stored, and KWallet's lost attributes file cannot be told from "never stored".
- **KeePassXC as installed asks before a program reads an item,** so a `get` after each start of the app is `Locked` until `unlock`. KWallet is `Locked` until the app's first `unlock`, also when the sign-in opened the wallet.

**What the run with KeePassXC showed (2026-12-28).** KeePassXC 2.7.10 refuses a secret in which its reference is found, anywhere and in any case of letters: `{REF:<T, U, P, A, N or I>@<T, U, P, A, N, I or O>:<one character or more that is no }>}` (`EntryAttributes.cpp:323-330`).

- **For every content type:** `Item::setSecret` looks at the bytes before it looks at the type (`Item.cpp:306-309`). The check is in 2.7.0, 2.7.10, 2.7.12 and the branch `develop`, and not in 2.6.0 or 2.6.6; the releases between were read in part. It reads the bytes as text up to the first byte 0, so a reference behind one is taken.
- **Nothing is changed when it is read.** A secret of ours is an attachment, which KeePassXC gives back as it is. `{TITLE}`, `{USERNAME}`, `{T-CONV:...}` and other placeholders came back unchanged. As `text/plain` they do not: `secret-tool` stored `{TITLE}` and read the item's label. This is one more reason for `application/octet-stream`.
- **The old secret stays,** also after a restart of KeePassXC. A new name is left as an item without a secret, which reads as none, counts as a name, and goes with a `delete`.
- **The answer is `Refused`** for a new and for an old name. For an old one it was `Unavailable`, which promises less than is so: `SetSecret` says `InvalidArgs` before it changes anything.
- **The form in the keyring stays.** The half could store such a value in another form (its bytes encoded, marked by the content type). An older version of the app would then read the encoded bytes as the secret, and every version after it has to know two forms, for a text that no key and no token of a server holds. An app that has to keep such a text encodes it itself.

### 11.9 What building the Android half changed (2026-12-27)

No byte of the file, no value of the key and no message changed. It ran on a JVM over the JDK's cipher and real files, and not on a phone.

- **On API 30 a null from `getKey` is no proof that the key is gone** (read in the sources of Android 11, `AndroidKeyStoreSpi.engineGetKey` and `KeyStore.contains`): it is also what a service that did not answer gives. A put would then have made a new key, and `KeyGenerator` deletes the old one first there. So on API 30 the half asks the service something that throws when it does not answer (the delete of an alias that no key has), and then asks for the key again. From API 31 null is certain. `containsAlias` hides every failure on every API, so nothing uses it.
- **Two processes are covered.** Every call holds the lock of a file `.lock` in the store's folder, the making of the key included; else two first puts would each make a key, and the second one would end the first one's.
- **The key is made last.** `in_hardware` with a key that is there is check 6. With no key nothing is known, so the put looks at the file and the count first (check 7) and finds out by making the key: a put that is refused makes none, and the answer for a new software key is still `NoHardware`.
- **`UnknownVersion` and `Corrupt` before the key:** a file that is damaged or of a newer version is judged by its bytes, and the Keystore is not asked.
- **A version or a key number of 0 is `Corrupt`,** as on Windows: a power cut can leave a file of zeros, and a put must be able to replace it. One above 1 is `UnknownVersion`. `BlobCodec.kt` decides it in one constant, for the maintainer's answer (section 12).
- **A key whose level is `UNKNOWN` is `Unavailable` for `in_hardware`,** not `NoHardware`, since that is not certain.
- **"None" also asks once more whether the user is unlocked,** since the names in a closed folder read as missing.
- **The turn is free before the answer goes out,** where the Rust engine does it the other way round: a cancel that comes right after an answer then makes no later call `Busy`.

### 11.10 What the review of the Android half changed (2026-12-27)

No byte and no answer changed. `UnknownVersion` stays on Android.

- **The contract says more** (the head of `wire-vectors.txt`): a put that was cancelled, or that the host ended, can have stored; when `NoHardware` comes after check 7 and when `Locked` comes before 6; what a get judges before the key; a level with no name; a call that still waits at the close. The engine and the Apple and Linux halves were read against it. None contradicts it: `NoHardware` comes before `Locked` on Linux, as the text says, and the engine's `KeptIn::Software` no longer covers "the system does not say".
- **The key that was judged is the key that is used,** in a put and in a get.
- **The sync of the new file is a step of its own,** and tests hold the order: write, keep, rename, sync of the folder; and in a `clear`, sync, then the key.
- **The lines that name Android's classes are held word for word** by a source test, since a JVM runs none of them. A device shows that they work (the plan's SS-16B).
- **A key that the Keystore lists and cannot use** keeps every get and put `Unavailable` until a `clear`. The crate's docs say so, and that a locked phone keeps no secret from code that runs as the app.

### 11.11 What building the Windows half changed (2026-12-27)

Task SS-8, the basic protection alone. **No byte of section 6.2 changed,** and no answer. It ran over a stand-in for DPAPI and real files on Linux, and then on Windows (section 11.12).

- **A put looks once more right before its rename.** Between the engine's look and the rename a newer version of the app can store. Its file stays, and the put is `UnknownVersion`. The moment between that look and the rename is left.
- **A file that another program holds is tried again** (a virus scanner, an indexer, a file that is deleted and still open): 40 waits of 50 ms in one call on the files, for all its steps together. A put is three such calls, so it waits 6 s at most, under the app's 10 s. Then the call is `Io`, and what is held is as it was. That goes for a temporary file in a `clear` too.
- **"None" needs the folders too.** A file that is not found says "none" only when the user's local app data is a folder that can be read, and each folder below it is one or is certainly not there. A drive that is gone and a link to nothing are `Unavailable`.
- **The clean-up leaves files with this process's own id,** so a second half in the process needs no lock around it: the `static` lock of the plan is not there. A file that a dead process with the same id left waits for a later run.
- **`unlock` has Windows encrypt and decrypt a fixed text,** so a PC that cannot make its first master key is `Unavailable` there and not at the first put. It writes no file. `security` is `Unavailable` when Windows gives no folder, as every other call is.
- **A name in another case is ours.** Windows finds `S-TOKEN.BLOB` by `s-token.blob`, so `count` and `clear` take it. `clear` also takes names that no app of today can store: a newer version may allow them.
- **The put's file is renamed through its own handle** (after the review). It stays open from its making to its last name, shared with nobody, and is a write-through handle. Three pages of Microsoft's carry this:
  - `CreateFileW`: write-through "also causes NTFS to flush any metadata changes, such as a time stamp update or a rename operation, that result from processing the request", and "Not all hard disk hardware supports this write-through capability". So on NTFS the rename is on the disk before the `Ok`, where the disk obeys. No page says it of another file system, and no power was cut to try it.
  - `FILE_RENAME_INFORMATION`: with POSIX semantics a file is replaced "even if there are existing handles to it", and these stay valid. The page does not say what a handle does that shares no delete; the run on Windows records it. A file that is marked read-only is not replaced: `Io`.
  - The headers have the class from Windows 10, version 1607. A file system without it gets the older class through the same handle.
- **Why:** `DeleteFileW` opens a file by its name and marks it in a second step. A clean-up of another process could open the temporary file, the put rename it over the secret, and the mark then delete the secret that was just stored. The fault was found by reading and not reproduced. Now the clean-up cannot open the file at all, and it deletes through a handle too.
- **A description, a prompt or a key for the machine** would not show in any answer, so a source test holds the two calls word for word.

### 11.12 What three runs on Windows showed (2026-12-27)

GitHub's Windows Server 2022 (build 20348), Server 2025 (26100) and Windows 11 on Arm (26200), each three times; none has a security chip. In the second and the third run every test of the crate passed on all three. No byte of the format changed.

- **As designed:** the fixed vector over the real DPAPI and the real digest; a file of another user is 0x8009000B, so `KeyLost`, in both directions; a wrong entropy is 13; DPAPI adds 219 bytes; a kill at each step; two processes, 100 puts each, none refused.
- **A second user of the machine, with a local account,** the same on all three systems:

  | | Windows | The store |
  | --- | --- | --- |
  | its own put and get | opens | the secret |
  | the user changed the password | opens | the secret |
  | the file of the master key away | 0x8009000B | `KeyLost` |
  | the file back | opens | the secret |
  | an administrator set a new password | 0x8009000B | `KeyLost` |
  | the old password set again | opens | the secret |
  | a new secret after a reset | opens | the secret |

  So 0x8009000B is right on the list, a file that does not open is rightly kept, and `blob/codes.rs` needs no other code for these cases. The key's file lies in `AppData\Roaming\Microsoft\Protect\<the user's number>`, hidden and marked as a system file.
- **The fault that the review found was real.** For a minute a loop put a file the old way, closed and renamed by name, beside a sweep by name:

  | | Puts | Stored, then gone |
  | --- | --- | --- |
  | Windows 11 on Arm | 147,260 | 11,108 |
  | Server 2025 | 62,699 | 3,539 |
  | Server 2022 | 58,354 | 1 |

  The table is the second run's. The third lost 12,339 of 82,810, 3,536 of 65,504 and 15 of 75,955. The new way, through the file's handle, beside a sweep in another process: 4,340 to 5,000 puts in these two runs, none lost and none refused.
- **Windows itself opens a block with bytes behind it,** so the length in our file is needed.
- **A target that another program holds without sharing the delete** gives code 32 and, after the waits, `Io`. One that is marked read-only is `Io`.
- **Bytes 10 to 25 of a file can be changed and it still opens,** as the exact secret. They are the 16 bytes of DPAPI's own block that hold the id of the provider. Every other byte is refused: `Corrupt` or `UnknownVersion` for the first, `KeyLost` for the id of the master key (byte 30 on), `Unavailable` from byte 46 on for some. Microsoft documents no layout of the block; an open program that reads it (impacket's `dpapi.py`) lets the check begin behind the block's first 20 bytes.
  - **What holds:** the digest covers the app, the name and the secret, so what opens is the secret that was stored, for no other name and no other app. A test changes every bit of a file and holds this.
  - **Why the format stays:** whoever can change these bytes can write the file, and so put an older one in its place, delete it, or as the same user write a new one that is right. The change shows nothing and gives no other secret. It could carry 16 bytes of somebody's own past a reader that expects one form for each file, and nothing here compares files or signs them. To cover the bytes, the format would need a digest over the whole block outside the encryption, which anyone can work out again, or a second encryption; neither stops the one who can write. To compare the id with today's would make a file of a later Windows unreadable.
- **Windows follows the variable `USERPROFILE`** (against section 7, which says "not from the variable"). A program that was started with another one got the folder `AppData\Local` below that one from `SHGetKnownFolderPath`. With another `LOCALAPPDATA` alone it got the user's own. So whoever starts the program chooses its folder.
  - **What it gives:** the store finds none of the old secrets and answers `None`, and new ones go into the other folder, encrypted for the user. Another program of the user can do more than that already (section 8). A tool that starts the app as another user with the first one's variables does it by mistake: that folder is then closed to it, and the store is `Unavailable`, as the first run showed.
  - **What it does not give:** no secret opens for anyone else.
  - **Not known:** whether the call with the user's token goes past the variable. A script asked it in one process and got the user's own folder each time, also without a token and with `USERPROFILE` changed. It had asked once before it changed the variable, and the children say otherwise, so its answers tell nothing. Nothing in the crate rests on them.
- **Not seen:** Windows 10, Windows 11 on an Intel or AMD PC, a domain, a Microsoft account, a power cut, a virus scanner.

## 12. The maintainer's answers (2026-12-26 and 2026-12-27)

"yes to all", as recommended, to the questions as the coordinator put them:

| | Decided |
| --- | --- |
| Q1 | A Mac app with no signature from an Apple account gets no secure store, and a clear error. The login keychain is not in 0.1.0. |
| Q2 | Windows' own encryption for the user (DPAPI) now, the security chip later. **Changed on 2026-12-27:** both in 0.1.0, and the developer chooses. |
| Q3 | Linux: the desktop's keyring, an error where there is none, never a plain file. |
| Q4 | The developer has to name the strength. |
| Q5 | iPhone: readable only while the phone is unlocked. |
| Q6 | iPhone: old secrets are erased when the app is installed again. |
| Q7 | First part, yes: the crates' names, the messages, the features and the fuzz targets. **Second part, still open:** the Windows file's bytes (section 6.2) are shown to the maintainer separately, before anything is built on them. The second reader (SS-0B) checked the bytes on 2026-12-26 and rebuilt the example; the maintainer's yes is still open. Since 2026-12-27 the same goes for the bytes with the chip (section 6.3); the second reader rebuilt them that day (SS-0C). |
| Q8 | One small plain settings file, never secrets, not moved to a new phone. |

**Decided on 2026-12-27:**

| | |
| --- | --- |
| Windows | Two protections, basic and basic plus the PC's security chip. The developer names one. Both are in 0.1.0. |
| Windows Hello | Proposed for right after 0.1.0, together with fingerprint and face unlock on phones and Macs. Not in 0.1.0. |
| The new file format | The maintainer approved it on 2026-12-27, for both protections, with `UnknownVersion` as an answer of its own. |

**What the yes is for, in short.** You approve how a secret is written into its file on Windows, for both protections. In the basic one, Windows encrypts the secret for the signed-in user. In the stronger one, each secret is first locked with a new random key, and that key is locked by the PC's security chip. Windows' own encryption goes around both. The parts are well-known ones that come with Windows; we add no package and invent no encryption. A second reader rebuilt both formats from the description alone, and every byte was the same. Once 0.1.0 is out, we must be able to read these files for ever. The stronger one stops someone who has a copy of the disk, even with the Windows password. One gap stays: Windows sometimes writes a program's memory to the disk, and only an encrypted disk helps there. Neither one stops another program that the user runs. If the chip is cleared or the mainboard is replaced, the secrets are gone and the user signs in to the app again. We have not tried the chip on a real PC yet, and we do that before we build it.

**Four more things are the maintainer's:**

1. **Android and `UnknownVersion`.** The approved Android design answers `Corrupt` for an unknown version or key number. *Proposed:* the same new answer there, so that all platforms say the same. No byte changes and nothing is built yet.
2. **A virtual Windows PC for tests.** On 2026-12-12 the answer was "no Windows virtual machine" ([D-DESKTOP-06](../decisions.md#d-desktop-06)). A cleared chip and a cloned disk can be tried safely only in one. The plan (SS-8C) says what it needs.
3. **May the virtual PC stand in for a real one,** if no real one is there before 0.1.0? The plan's cut line has what speaks for and against it.
4. **Three keyring programs for the Linux tests.** GNOME Keyring, KWallet and KeePassXC, in a container image on the Linux machines and not on the machines themselves: about 150 MB to load, 580 MB on disk (section 4.4). *Proposed:* yes. If the machines have no program that runs containers, that one program would have to be installed there. Without this, the Linux half is tested against our own fake keyring only.

One Mac day is shared with the other plans, and the maintainer is asked again before it is rented. The try with a free Apple account (task SS-0A) still needs the maintainer's time.

The questions in full, with what each choice means and costs, stay here as the record of why:

**Q1. A Mac app that is not signed with a profile from an Apple account gets no secure store in 0.1.0. Agreed?** Apple's stronger keychain works only for an app signed with such a profile. A developer's first `framebind run mac` has none. The older keychain would work without one, but it asks the user again after every rebuild and protects less than it seems to. *Recommended: yes,* with a clear message, and `framebind build mac` learns to take a profile. *Cost:* a Mac developer needs an Apple account to try the store. By Apple's table the free one is enough to develop and test; its profile lasts 7 days. Giving the app to others needs the paid programme. **We need your help once:** a small try with a free account on your own Mac (task SS-0A says what to click). If it works, the strong way on the Mac is tested before 0.1.0; if not, it stays untested there and only the same code on iPhones is. The other Apple tests need one rented Mac day.

**Q2. Windows: Windows' own user encryption now, the security chip later?** Windows can encrypt for the signed-in user (DPAPI). Any program that the user runs can undo it, and so can the administrator of a company's domain. A key in the PC's security chip (TPM) would also protect a stolen copy of the disk whose password is known, but not against programs the user runs. We noted the chip as the plan earlier. *Recommended: DPAPI alone in 0.1.0, the chip after it,* with room in the file for it. *Cost of waiting:* the disk copy case stays open. *Cost of doing it now:* a larger task, a second encryption step of our own, and lost secrets when the chip is reset.

**Q3. Linux: only the desktop's keyring?** GNOME, KDE and a few other programs offer a keyring. A bare system may have none. *Recommended: use it, and refuse where there is none; Flatpak's own way after 0.1.0,* because it needs an encryption package we do not have yet, and Flatpak is not in 0.1.0. The secret crosses the user's own message bus unencrypted; the encrypted way is old, needs three new packages, and stops only programs that could ask the keyring anyway. *Cost:* without a keyring an app cannot keep a secret and must ask its user each time. A user with a second, locked keyring may be asked to open it.

**Q4. The developer has to name the strength when opening the store. Agreed?** There is no plain way to open it. One writes `SecureStore::app_only()` (no other program may read it; refused on Windows and Linux) or `SecureStore::any_strength()` (whatever the system has). *Recommended: yes.* Nobody chooses the weaker protection without having written it, as we decided for plugin channels before. *Cost:* one more thing to understand at the first use, and an app that writes `app_only` keeps nothing on Windows and Linux. What Memento writes there is a later question of the app.

**Q5. iPhone: may the app read its secrets while the phone is locked?** "Only while unlocked" protects a phone that is taken while locked. "After the first unlock" would let an app work in the background, which Framebind apps do not do in 0.1.0. *Recommended: only while unlocked.* *Cost:* an app that later works in the background needs a setting for it. On Android the approved answer was the other one, because of faults in Android 12 to 14; the docs state the difference.

**Q6. iPhone: erase old secrets when the app is installed again?** iPhones keep an app's secrets after the app is deleted. Android removes them. *Recommended: yes, the first start of a new install erases what an old one left,* so a new owner or a new start does not find old keys. *Cost:* a user who deletes and installs the app again signs in again. It is the one place where our code deletes secrets by itself, so its code gets the strictest review. App extensions cannot use the store in 0.1.0.

**Q7. Two approvals.**
- **First, the new parts:** four new crates to publish (`framebind-settings`, and the secure store's Rust, Apple and desktop crates), the additions to the approved messages (the strength switches, unlock, two security answers), the two changed Android behaviours of section 11, more features of the `windows` package we already have, Apple's `Security` framework, and two more fuzz targets. **No new outside package.** *Recommended: yes.* *Cost:* four names on crates.io that stay for good.
- **Second, the bytes of the Windows file** (section 6.2). They are written out now, with one worked example. A second reader checks them before you are asked (task SS-0B). *Recommended: approve after that check.* *Cost:* a format we must be able to read for ever.

**Q8. Settings: the same small file everywhere?** One plain file per app, in the app's own folder on each system, read at start and saved in the background. Not in backups on Android and iPhones; on Linux and Windows we cannot promise that. Not carried to another PC. Our own strict file format, version 1. *Recommended: yes, as section 7 has it.* It also answers the three open questions of the older plan (a crate of its own, when it saves, its format). *Cost:* a user's settings do not come along to a new phone; an app that wants that uses `files()` or its server.

## 13. Sources

1. Apple, [TN3137, On Mac keychain APIs and implementations](https://developer.apple.com/documentation/technotes/tn3137-on-mac-keychains), with its part on backing up a file-based keychain.
2. Apple, [Sharing access to keychain items among a collection of apps](https://developer.apple.com/documentation/security/sharing-access-to-keychain-items-among-a-collection-of-apps).
3. Apple's headers in the MacOSX SDK of Xcode-beta on this Mac: `Security.framework/Headers/SecItem.h`, `SecBase.h`, `SecKeychain.h`.
4. Apple, [TN3125, Inside Code Signing: Provisioning Profiles](https://developer.apple.com/documentation/technotes/tn3125-inside-code-signing-provisioning-profiles).
5. Apple, [Supported capabilities (macOS)](https://developer.apple.com/help/account/reference/supported-capabilities-macos/); the marks read from the page's HTML on 2026-12-26: "Keychain sharing" has one in the columns ADP, Developer ID and Apple Developer.
6. Apple Platform Security, [Keychain data protection](https://support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web).
7. Apple, [Protecting keys with the Secure Enclave](https://developer.apple.com/documentation/security/protecting-keys-with-the-secure-enclave).
8. Apple Developer Forums, posts of Apple's support engineer on -34018, app groups on macOS and personal teams, read as search extracts (the forum refused the pages themselves): threads [114456](https://developer.apple.com/forums/thread/114456), [759481](https://developer.apple.com/forums/thread/759481), [733449](https://developer.apple.com/forums/thread/733449), [705932](https://developer.apple.com/forums/thread/705932). Which thread holds the sentence on app groups was not noted by the search.
9. Apple Developer Forums on questions after a rebuild, read as search extracts: [98484](https://developer.apple.com/forums/thread/98484), [687712](https://developer.apple.com/forums/thread/687712), [844097](https://developer.apple.com/forums/thread/844097).
10. Apple, [kSecUseDataProtectionKeychain](https://developer.apple.com/documentation/security/ksecusedataprotectionkeychain).
11. Apple, [Restricting keychain item accessibility](https://developer.apple.com/documentation/security/restricting-keychain-item-accessibility).
12. Apple Platform Security, [Data Protection classes](https://support.apple.com/guide/security/data-protection-classes-secb010e978a/web).
13. Apple Developer Forums, [thread 36442](https://developer.apple.com/forums/thread/36442) (search extract).
14. Microsoft, [CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata).
15. Google, [Improving the security of Chrome cookies on Windows](https://security.googleblog.com/2024/07/improving-security-of-chrome-cookies-on.html) (search extract): DPAPI "does not protect against malicious applications able to execute code as the logged in user".
16. Microsoft, [CREDENTIALW](https://learn.microsoft.com/en-us/windows/win32/api/wincred/ns-wincred-credentialw).
17. Microsoft, [CNG Key Storage Providers](https://learn.microsoft.com/en-us/windows/win32/seccertenroll/cng-key-storage-providers). It lists no algorithms for the platform provider.
18. Microsoft, [NCryptImportKey](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptimportkey) and [Advancing key protection in Windows using VBS](https://techcommunity.microsoft.com/blog/windows-itpro-blog/advancing-key-protection-in-windows-using-vbs/4050988) (search extracts).
19. Microsoft, [Windows Data Protection](https://learn.microsoft.com/en-us/previous-versions/ms995355(v=msdn.10)), October 2001, on Windows XP: old, and the one page that explains the master keys, a password change and the domain's backup key.
20. Microsoft, [CryptUpdateProtectedState](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptupdateprotectedstate).
21. Microsoft, [KNOWNFOLDERID](https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid).
22. Microsoft, [Understanding how packaged desktop apps run on Windows](https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-behind-the-scenes).
23. KDE, [kwallet](https://github.com/KDE/kwallet): `kwalletfreedesktopservice.cpp` at the tags v5.97.0 to v6.13.0 and on master (the plain transfer is absent in v5.97.0 to v5.99.0 and present from v5.100.0); at v6.13.0 `kwalletfreedesktopattributes.cpp` (the attributes file) and `kwalletfreedesktopcollection.cpp` (`text/` types become a string). The start with 5.97: [bug 466197](https://bugs.kde.org/show_bug.cgi?id=466197) (search extract).
24. Flatpak, [Secret portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Secret.html).
25. Linux manual, [user-keyring(7)](https://man7.org/linux/man-pages/man7/user-keyring.7.html).
26. Debian, package versions of [kwallet-kf5](https://sources.debian.org/api/src/kwallet-kf5/) and [kf6-kwallet](https://sources.debian.org/api/src/kf6-kwallet/).
27. Flatpak, [Sandbox permissions](https://docs.flatpak.org/en/latest/sandbox-permissions.html): "D-Bus access is filtered by default". It does not name the Secret Service.
28. freedesktop.org, [Secret Service API](http://specifications.freedesktop.org/secret-service/latest-single/).
29. GNOME, [Keyring security FAQ](https://wiki.gnome.org/Projects/GnomeKeyring/SecurityFAQ).
30. GNOME, [gnome-keyring](https://github.com/GNOME/gnome-keyring), on master, 2026-12-26: `pkcs11/secret-store/gkm-secret-collection.c`, `daemon/dbus/gkd-secret-session.c` (the plain transfer).
31. Microsoft, [DPAPI MasterKey backup failures](https://learn.microsoft.com/en-us/troubleshoot/windows-server/certificates-and-public-key-infrastructure-pki/dpapi-masterkey-backup-failures).
32. Microsoft, [CryptUnprotectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptunprotectdata).
33. AOSP, read on 2026-12-27 in the mirror [platform_frameworks_base](https://github.com/aosp-mirror/platform_frameworks_base) on main: `RemovePackageHelper.java` ("Step 6", an uninstall) and `PackageManagerService.java` (`clearApplicationUserDataLIF`, "clear data") call `AppDataHelper.clearKeystoreData`, which calls the Keystore's `clearNamespace`. Not checked on a phone.
34. Apple, [File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/FileSystemOverview/FileSystemOverview.html).
35. Apple, [Hardened Runtime](https://developer.apple.com/documentation/security/hardened-runtime).
36. freedesktop.org, [XDG Base Directory Specification](https://specifications.freedesktop.org/basedir/latest/).
37. Microsoft, [Process Security and Access Rights](https://learn.microsoft.com/en-us/windows/win32/procthread/process-security-and-access-rights).
38. Apple, [Security, `SecItemDb.c`](https://github.com/apple-oss-distributions/Security/blob/main/keychain/securityd/SecItemDb.c), `s3dl_query_row`: `errSecDecode` calls `SecServerDeleteCorruptedItemAsync` and clears the error. Published source; the version for macOS 26.5 is source 69.
39. Apple, [Manage storage on iPhone](https://support.apple.com/guide/iphone/manage-storage-on-iphone-iph47c931112/ios) (search extract): offloading "keeps its documents and data".
40. KeePassXC, [`src/fdosecrets/objects`](https://github.com/keepassxreboot/keepassxc/tree/develop/src/fdosecrets/objects) on develop, 2026-12-26: `Service::searchItems` ("we can only search unlocked collections"), `Collection::createItem` (always a prompt object), `Item::locked` (allowed for each client).
41. oo7, [linux-credentials/oo7](https://github.com/linux-credentials/oo7), `server/`, 2026-12-26.
42. Microsoft, [Naming Files, Paths, and Namespaces](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file). Its list has COM1 to COM9 and LPT1 to LPT9; 0 is added here to be safe.
43. Linux manual, [ptrace(2)](https://man7.org/linux/man-pages/man2/ptrace.2.html).
44. Microsoft, [NCryptCreatePersistedKey](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptcreatepersistedkey), [NCryptFinalizeKey](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptfinalizekey), [NCryptOpenKey](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptopenkey), [NCryptEncrypt](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptencrypt), [NCryptDecrypt](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptdecrypt), [NCryptDeleteKey](https://learn.microsoft.com/en-us/windows/win32/api/ncrypt/nf-ncrypt-ncryptdeletekey).
45. Microsoft, [Key Storage Property Identifiers](https://learn.microsoft.com/en-us/windows/win32/seccng/key-storage-property-identifiers).
46. Microsoft, "Using the Windows 8 Platform Crypto Provider and Associated TPM Functionality" and the sample tool beside it, [PCPTool.v11](https://github.com/microsoft/TSS.MSR/tree/main/PCPTool.v11): the provider's functions and properties, the key's file, and `PcpToolDecrypt` in `exe/SDKSample.cpp`, which opens a key by its name; `dll/TPM20.cpp`, which reads `fixedTPM` and `fixedParent` out of the opaque key blob. The sample uses the older PKCS #1 padding, not OAEP. Of 2012, and the one description of the provider's own properties that was found.
47. Microsoft, [Using Microsoft Pluton Key Storage Provider (preview)](https://learn.microsoft.com/en-us/windows/win32/seccng/pluton-ksp-preview-usage). Another provider than ours, in preview; read for its sample of RSA-OAEP and its error codes. It may offer keys for the whole machine only, so we do not use it.
48. Microsoft, [CNG Algorithm Pseudo-Handles](https://learn.microsoft.com/en-us/windows/win32/seccng/cng-algorithm-pseudo-handles) (from Windows 10), [BCRYPT_AUTHENTICATED_CIPHER_MODE_INFO](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/ns-bcrypt-bcrypt_authenticated_cipher_mode_info), [BCryptDecrypt](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/nf-bcrypt-bcryptdecrypt), [BCRYPT_RSAKEY_BLOB](https://learn.microsoft.com/en-us/windows/win32/api/bcrypt/ns-bcrypt-bcrypt_rsakey_blob).
49. Microsoft, [TPM fundamentals](https://learn.microsoft.com/en-us/windows/security/hardware-security/tpm/tpm-fundamentals), "Anti-hammering".
50. Microsoft, [Troubleshoot the TPM](https://learn.microsoft.com/en-us/windows/security/hardware-security/tpm/initialize-and-configure-ownership-of-the-tpm).
51. Microsoft, [TPM recommendations](https://learn.microsoft.com/en-us/windows/security/hardware-security/tpm/tpm-recommendations).
52. Microsoft, [Windows 11 requirements](https://learn.microsoft.com/en-us/windows/whats-new/windows-11-requirements): the TPM 2.0, and that a virtual TPM "is emulated in the guest VM independent of the Hyper-V host TPM".
53. Svenda and others, [TPMScan: A wide-scale study of security-relevant properties of TPM 2.0 chips](https://crocs.fi.muni.cz/_media/publications/pdf/2024-ches-tpmscan.pdf), CHES 2024: table 2 (algorithms), sections 5.2 and 6 (times).
54. W3C, [Device Bound Session Credentials](https://w3c.github.io/webappsec-dbsc/), section 2.1: written of a browser's signing keys; it expects their use to be "available for any program running as the user".
55. Chromium, [`crypto/unexportable_key.h`](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/crypto/unexportable_key.h) and `unexportable_key_win.cc`, on main, 2026-12-27.
56. Dell, [error 80090016 after a system board replacement](https://www.dell.com/support/kbdoc/en-us/000137758) (search extract; the page refused to be read).
57. Microsoft, [Key Storage and Retrieval](https://learn.microsoft.com/en-us/windows/win32/seccng/key-storage-and-retrieval), and a [question on Microsoft's forum](https://learn.microsoft.com/en-us/answers/questions/5854610/cng-ncrypt-persisted-key-not-found-after-vm-image) on a key after a disk image was moved. That key was one of the software provider.
58. OMRF, [hsec](https://github.com/OMRF/hsec), `tpm.py` and its README, 2026-12-27: another project's tool that makes such a key and unwraps OAEP with SHA-256 on a real PC.
59. Microsoft, [Get-Tpm](https://learn.microsoft.com/en-us/powershell/module/trustedplatformmodule/get-tpm).
60. Microsoft, [Update your security processor (TPM) firmware](https://support.microsoft.com/en-us/windows/update-your-security-processor-tpm-firmware-94205cbc-a492-8d79-cc55-1ecd6b0a8022): its steps have a clear of the TPM.
61. GitHub, [community discussion 160645](https://github.com/orgs/community/discussions/160645) and [kalebteccom/browxai, pull request 479](https://github.com/kalebteccom/browxai/pull/479) (December 2026).
62. [CVE-2023-27706](https://nvd.nist.gov/vuln/detail/CVE-2023-27706) (its text read through NVD's interface), and RedTeam Pentesting, [Bitwarden Heist](https://blog.redteam-pentesting.de/2024/bitwarden-heist/).
63. Microsoft, [Windows Hello](https://learn.microsoft.com/en-us/windows/apps/develop/security/windows-hello) and [KeyCredential](https://learn.microsoft.com/en-us/uwp/api/windows.security.credentials.keycredential).
64. Microsoft, [Tbsi_GetDeviceInfo](https://learn.microsoft.com/en-us/windows/win32/api/tbs/nf-tbs-tbsi_getdeviceinfo). The value 0 for "version unknown" is in Windows' header (`TPM_VERSION_UNKNOWN`, read in the `windows` crate 0.62.2).
65. Microsoft, the texts of the error codes: [TPM](https://learn.microsoft.com/en-us/windows/win32/com/com-error-codes-6) and [security](https://learn.microsoft.com/en-us/windows/win32/com/com-error-codes-4).
66. User reports, not checked: [Framework's forum](https://community.frame.work/t/press-y-to-reset-ftpm/74637) (some days after a BIOS update, with AMD processors) and [TechPowerUp's forum](https://techpowerup.com/forums/threads/new-cpu-installed-ftpm-nv-corrupted-error-after-new-cpu-install-edit-solved-thread-can-be-closed.300046) (a new processor; search extract).
67. [CVE-2017-15361](https://nvd.nist.gov/vuln/detail/CVE-2017-15361) (its text read through NVD's interface), and Germany's BSI, [Analysis of Microsoft's interim measures](https://www.bsi.bund.de/EN/Service-Navi/Publikationen/Studien/SiSyPHuS_Win10/AP21/SiSyPHuS_AP21_node.html): the update "does not modify the generation of the storage root key".
68. Microsoft, the TPM 2.0 reference code, [ms-tpm-20-ref](https://github.com/microsoft/ms-tpm-20-ref): `Import.c` ("FixedTPM and fixedParent must be CLEAR") and `Create.c` (an attempt "to inject sensitive data for an asymmetric key" is an error).
69. Read on 2026-12-27: Apple, [Security-61901.120.67](https://github.com/apple-oss-distributions/Security/blob/Security-61901.120.67/keychain/securityd/SecItemDb.c), `SecItemDb.c:588` and `:601`, which Apple's list for [macOS 26.5](https://github.com/apple-oss-distributions/distribution-macOS/blob/macos-265/release.json) names; and the release notes of iOS 26.4, [27](https://developer.apple.com/documentation/ios-ipados-release-notes/ios-ipados-27-release-notes) and 27.2 and of macOS 26.4, 26.5, [27](https://developer.apple.com/documentation/macos-release-notes/macos-27-release-notes) and 27.2, searched for "keychain" and "SecItem": no hit. Those of iOS 27.1 were not found.
70. Developers' reports of 2026, search extracts, not checked: [notesd, issue 106](https://github.com/cassiozen/notesd/issues/106), [reapps, pull request 693](https://github.com/fundacja-reborn/reapps/pull/693).
71. A Microsoft developer's post of 12 February 2004 in the newsgroup [microsoft.public.platformsdk.security](https://groups.google.com/g/microsoft.public.platformsdk.security/c/8Ws8187oyOk), on Windows XP and Server 2003.
72. Microsoft, [DPAPI backup keys on Active Directory domain controllers](https://learn.microsoft.com/en-us/windows/win32/seccng/cng-dpapi-backup-keys-on-ad-domain-controllers). It speaks of domain users only.
73. Debian 13.8, the package list `main/binary-amd64/Packages` of 2026-11-21, and the packages' copyright files at metadata.ftp-master.debian.org. The sums were worked out by following each package's dependencies, the first choice where there are several.
74. GNOME, gnome-keyring at the tag 48.0, `daemon/gkd-main.c` (`--unlock`, `read_login_password`).
75. KDE, kwallet at the tag v6.13.0, `src/runtime/kwalletd/main.cpp` (`checkPamModule`) and `kwalletd.cpp` (`internalOpen`, `pamOpen`).
76. KeePassXC at the tag 2.7.10, `src/main.cpp`, `src/core/Config.cpp`, `src/fdosecrets/FdoSecretsSettings.cpp`, `src/cli/Import.cpp`.
77. AOSP, [keystore2](https://android.googlesource.com/platform/system/security/+/refs/heads/main/keystore2/src/) on main, 2026-12-27: `enforcements.rs`, `super_encryption_required`, and `super_key.rs`, `handle_super_encryption_on_key_init`. For Android 11: `keystore/java/android/security/KeyStore.java` on `android11-release`, `getInvalidKeyException`.
78. OpenJDK 17, [`GaloisCounterMode.java`](https://github.com/openjdk/jdk17u/blob/master/src/java.base/share/classes/com/sun/crypto/provider/GaloisCounterMode.java) (`createIv`) and `KeyStore.java` (`getInstance`).
79. Apple, the Security sources at the tag of source 69, read on 2026-12-27: `keychain/securityd/SecDbQuery.c:469` (`query_add_match` counts `kSecMatchLimit` as a match), `SecItemServer.c:3410` ("match not supported by delete"), `OSX/libsecurity_keychain/lib/SecItem.cpp:4702` ("Match constants are only supported on iOS for SecItemCopyMatching, and will generate an error if passed to other SecItem API functions"; the Mac's own layer takes them out first), and `OSX/sec/ipc/server_entitlement_helpers.c:115` to `:150` (on a Mac, entitlements that no profile stands behind give no access group) and `:166` to `:181` (the group of smart cards is added); `SecItemServer.c:2691` (a write leaves that group out).
80. Apple, [Working with Concurrency](https://developer.apple.com/documentation/security/working-with-concurrency), read on 2026-12-27: on macOS "avoid calling the functions from multiple operations, work queues, or threads concurrently"; "In iOS, all the functions in this API are thread-safe and reentrant".
