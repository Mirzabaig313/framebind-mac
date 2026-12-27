//! Device identity and receiving the account key (formats §3, §4).
//!
//! ```text
//! identity          = crypto_box_keypair()                        X25519, raw 32-byte secret
//! publicKey (wire)  = base64url(pk), 43 chars
//! verification code = upper(hex(BLAKE2b(outlen 16, pk)[0..8])) as "ABCD EF01 2345 6789"
//! signing seed      = BLAKE2b(outlen 32, key = accountKey, msg = "memento/account-signing/v1")
//! signingPublicKey  = base64url(Ed25519 public key of the seed), 43 chars
//! grant             = base64url(crypto_box_seal(accountKey, pk)) = epk32 ‖ tag16 ‖ ct32
//! ```
//!
//! Mirrors `website/src/shared/lib/crypto/device-identity.ts` and
//! `device-authorization-crypto.ts`. Approving another device (sealing and signing) is not
//! part of v1, so this module only opens grants and derives the signing *public* key.

use std::fmt::Write as _;

use blake2::digest::consts::{U16, U32};
use blake2::digest::{Digest, FixedOutput, Update};
use blake2::{Blake2b, Blake2bMac};
use crypto_box::SecretKey;
use curve25519_dalek::montgomery::MontgomeryPoint;
use ed25519_dalek::SigningKey;
use zeroize::Zeroizing;

use super::encoding::{b64url_decode, b64url_encode, js_trim};
use super::keys::{AccountKey, KEY_BYTES, SecretBytes, boxed_secret, zeroed_secret};
use super::{CryptoError, fill_random};

/// Length of an X25519 key (public or secret).
pub const DEVICE_KEY_BYTES: usize = 32;
/// A sealed account key: ephemeral public key 32 ‖ Poly1305 tag 16 ‖ ciphertext 32.
pub const SEALED_ACCOUNT_KEY_BYTES: usize = 80;

/// The BLAKE2b *message* for the signing seed; the account key is the BLAKE2b *key*.
const SIGNING_DOMAIN: &[u8] = b"memento/account-signing/v1";
/// libsodium's minimum `crypto_generichash` output, of which the code shows the first 8 bytes.
const FINGERPRINT_HASH_BYTES: usize = 16;
const FINGERPRINT_BYTES: usize = 8;

/// This device's X25519 secret key, as libsodium's `crypto_box_keypair` stores it (raw 32
/// bytes; clamping happens at use). Wiped on drop; no `Debug`, `Display` or `Clone`.
///
/// ```compile_fail,E0277
/// fn needs_debug<T: std::fmt::Debug>() {}
/// needs_debug::<memento_core::crypto::device::DeviceSecretKey>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_clone<T: Clone>() {}
/// needs_clone::<memento_core::crypto::device::DeviceSecretKey>();
/// ```
pub struct DeviceSecretKey(SecretBytes);

/// This device's identity key pair (formats §4.1). The secret half never leaves the device;
/// the public half is sent with the approval request. No `Debug`, `Display` or `Clone`:
///
/// ```compile_fail,E0277
/// fn needs_debug<T: std::fmt::Debug>() {}
/// needs_debug::<memento_core::crypto::DeviceIdentity>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_clone<T: Clone>() {}
/// needs_clone::<memento_core::crypto::DeviceIdentity>();
/// ```
///
/// (With a trait it does have, the same paths compile.)
///
/// ```
/// fn needs_send_sync<T: Send + Sync>() {}
/// needs_send_sync::<memento_core::crypto::DeviceIdentity>();
/// needs_send_sync::<memento_core::crypto::device::DeviceSecretKey>();
/// ```
pub struct DeviceIdentity {
    secret: DeviceSecretKey,
    public: [u8; DEVICE_KEY_BYTES],
}

impl DeviceIdentity {
    /// A fresh key pair from the OS generator, like `crypto_box_keypair()`.
    pub fn generate() -> Self {
        let mut secret = zeroed_secret();
        fill_random(&mut secret[..]);
        Self::from_secret(secret)
    }

    /// Restores an identity from its stored secret key and recomputes the public key. Wipes
    /// the argument's copy.
    pub fn from_secret_bytes(bytes: [u8; DEVICE_KEY_BYTES]) -> Self {
        Self::from_secret(boxed_secret(bytes))
    }

    fn from_secret(secret: SecretBytes) -> Self {
        // X25519(clamp(sk), basepoint), as `crypto_scalarmult_base`.
        let public = box_secret_key(&secret).public_key().to_bytes();
        Self {
            secret: DeviceSecretKey(secret),
            public,
        }
    }

    /// The raw public key.
    pub fn public_key(&self) -> &[u8; DEVICE_KEY_BYTES] {
        &self.public
    }

    /// The public key as the server takes it: base64url without padding, 43 characters.
    pub fn public_key_wire(&self) -> String {
        b64url_encode(&self.public)
    }

    /// The raw secret key, **only** to put it into sealed storage (Android Keystore-wrapped)
    /// so [`from_secret_bytes`](Self::from_secret_bytes) can restore it. Never log, send or
    /// persist it any other way; wipe any copy.
    pub fn secret_bytes(&self) -> &[u8; DEVICE_KEY_BYTES] {
        &self.secret.0
    }
}

/// The verification code for a device public key (formats §4.3): unkeyed BLAKE2b with output
/// length 16 in the parameter block (not a truncated BLAKE2b-512), first 8 bytes, uppercase
/// hex in four groups of four, e.g. `"FF0F 2249 2F44 BAC4"`.
pub fn fingerprint(public_key: &[u8; DEVICE_KEY_BYTES]) -> String {
    let digest = Blake2b::<U16>::digest(public_key);
    debug_assert_eq!(digest.len(), FINGERPRINT_HASH_BYTES);
    let mut code = String::with_capacity(FINGERPRINT_BYTES * 2 + 3);
    for (i, byte) in digest[..FINGERPRINT_BYTES].iter().enumerate() {
        if i > 0 && i % 2 == 0 {
            code.push(' ');
        }
        write!(code, "{byte:02X}").expect("writing to a String cannot fail");
    }
    code
}

/// The account's signing public key (formats §3), base64url without padding: the Ed25519
/// public key of `seed = BLAKE2b(outlen 32, key = account key, message =
/// "memento/account-signing/v1")`. It identifies the account key; the server holds it.
pub fn account_signing_public_key(account_key: &AccountKey) -> String {
    // `SigningKey` wipes itself on drop (ed25519-dalek's `zeroize`); the seed is wiped too.
    let signing = SigningKey::from_bytes(&signing_seed(account_key));
    b64url_encode(signing.verifying_key().as_bytes())
}

/// `crypto_generichash(32, SIGNING_DOMAIN, accountKey)`: keyed BLAKE2b with output length 32
/// in the parameter block. Equivalent to the signing private key, so it is wiped on drop.
fn signing_seed(account_key: &AccountKey) -> Zeroizing<[u8; KEY_BYTES]> {
    let mut seed = Zeroizing::new([0; KEY_BYTES]);
    // Zero salt and personalisation, as `crypto_generichash` uses; given in full so nothing
    // depends on `blake2` zero-padding them.
    let mut mac = Blake2bMac::<U32>::new_with_salt_and_personal(
        account_key.secret_bytes(),
        &[0; 16],
        &[0; 16],
    )
    // Fails only for a key over 64 bytes or a salt or personalisation over 16.
    .expect("32-byte key and 16-byte salt and personalisation fit BLAKE2b");
    mac.update(SIGNING_DOMAIN);
    mac.finalize_into((&mut *seed).into());
    seed
}

/// The Ed25519 seed of [`account_signing_public_key`], for the frozen vector tests only
/// (`seedHex`). It is the account signing private key.
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub fn account_signing_seed(account_key: &AccountKey) -> [u8; KEY_BYTES] {
    *signing_seed(account_key)
}

/// Opens the sealed account key this device received on approval (formats §4.5), as the
/// website's claim path does, and checks that it belongs to the account.
///
/// 1. Trim with JavaScript `String.prototype.trim` semantics (the website trims here).
/// 2. Strict base64url decode (`BadEncoding`), exactly 80 bytes (`BadLength`).
/// 3. The ephemeral public key (the first 32 bytes) must be a point of the prime-order
///    subgroup (`Decrypt` otherwise; see below).
/// 4. `crypto_box_seal_open` with this identity (`Decrypt`: not sealed to this device, or
///    tampered), exactly 32 bytes (`BadLength`).
/// 5. The key's signing public key must equal both `status_signing_pk` (from
///    `GET …/status/<deviceId>`) and `account_signing_pk` (from `GET …/account-key`), the
///    website's stricter check; otherwise `SigningKeyMismatch`.
///
/// On any error the opened bytes are wiped and no key is returned. The caller still checks
/// `accountKeyVersion == 1` on the status response.
///
/// **Why step 3:** libsodium's `crypto_box_seal_open` refuses an ephemeral key that gives an
/// all-zero shared secret (any small-order point, such as `0`), because then anyone can make
/// a box that opens without the recipient's secret. crypto_box 0.9.1 has no such check, and it
/// multiplies with the clamped scalar reduced mod ℓ, so for a key with a small-order
/// component it also computes a different shared secret than libsodium would. Requiring a
/// torsion-free, non-small-order point closes both gaps. An honest `crypto_box_seal` always
/// passes (its ephemeral key is `crypto_box_keypair`'s, a multiple of the base point), so
/// this refuses only blobs libsodium would refuse or open differently.
pub fn open_sealed_account_key(
    sealed_wire: &str,
    me: &DeviceIdentity,
    status_signing_pk: &str,
    account_signing_pk: &str,
) -> Result<AccountKey, CryptoError> {
    let blob = b64url_decode(js_trim(sealed_wire))?;
    if blob.len() != SEALED_ACCOUNT_KEY_BYTES {
        return Err(CryptoError::BadLength);
    }
    let (epk, _) = blob
        .split_first_chunk::<DEVICE_KEY_BYTES>()
        .expect("an 80-byte blob starts with a 32-byte key");
    if !is_prime_order_point(epk) {
        return Err(CryptoError::Decrypt);
    }
    let opened = Zeroizing::new(
        box_secret_key(&me.secret.0)
            .unseal(&blob)
            .map_err(|_| CryptoError::Decrypt)?,
    );
    // Unreachable after the 80-byte check (32 + 16 + 32), kept as the website's own check.
    if opened.len() != KEY_BYTES {
        return Err(CryptoError::BadLength);
    }
    let mut key = zeroed_secret();
    key.copy_from_slice(&opened);
    let key = AccountKey::from_secret(key);

    // The signing keys are public, so a plain comparison is fine. On a mismatch `key` is
    // dropped here, which wipes it.
    let derived = account_signing_public_key(&key);
    if derived != status_signing_pk || derived != account_signing_pk {
        return Err(CryptoError::SigningKeyMismatch);
    }
    Ok(key)
}

/// Whether the X25519 public key `u` is a point of the prime-order subgroup: on the curve
/// (not its twist), torsion-free and not of small order (which also rules out the identity).
fn is_prime_order_point(u: &[u8; DEVICE_KEY_BYTES]) -> bool {
    // The sign bit is irrelevant: both Edwards points for `u` have the same order.
    MontgomeryPoint(*u)
        .to_edwards(0)
        .is_some_and(|p| p.is_torsion_free() && !p.is_small_order())
}

/// A `crypto_box` secret key for one operation. crypto_box 0.9.1's `SecretKey` wipes its
/// clamped scalar on drop but not its copy of the raw bytes, so build it only where it is
/// used and never keep it.
fn box_secret_key(secret: &[u8; DEVICE_KEY_BYTES]) -> SecretKey {
    SecretKey::from_bytes(*secret)
}

/// `sealedHash` of a raw 80-byte grant (formats §4.4 step 3): base64url of unkeyed BLAKE2b
/// with output length 32. It is what the approval message signs.
pub fn sealed_hash(sealed: &[u8]) -> String {
    b64url_encode(&Blake2b::<U32>::digest(sealed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_secret_key_moves_as_a_pointer() {
        assert_eq!(size_of::<DeviceSecretKey>(), size_of::<usize>());
    }
}
