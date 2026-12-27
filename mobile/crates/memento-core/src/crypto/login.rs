//! The sign-in credential (formats §1): the server receives `authHash`, never the password.
//!
//! ```text
//! stretched = Argon2id v1.3(UTF-8(NFKC(password)), salt16, m = 65536 KiB, t = 3..4, p = 1, 32 B)
//! authHash  = crypto_kdf_derive_from_key(32, 1, "mmauth01", stretched)
//! wire      = base64url(authHash), no padding, 43 chars
//! ```
//!
//! Mirrors `deriveAuthHash`, `assertAuthParams` and `deriveSubkey` in
//! `website/src/shared/lib/crypto/authHash.ts`. Changing any step changes every user's
//! credential; the website's `authHash.vectors.json` pins it.

use argon2::{Algorithm, Argon2, Block, Params, Version};
use base64ct::{Base64UrlUnpadded, Encoding};
use blake2::Blake2bMac;
use blake2::digest::FixedOutput;
use blake2::digest::consts::U32;
use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

use super::CryptoError;
use super::encoding::b64std_decode_exact;
use super::keys::{KEY_BYTES, SecretBytes, zeroed_secret};

/// The only algorithm the clients accept (`kdf.alg`).
pub const AUTH_KDF_ALG: &str = "argon2id13";
/// Argon2id memory in KiB. The clients' floor and ceiling are both 64 MiB.
pub const AUTH_KDF_M_KIB: u32 = 65536;
/// The accepted range of Argon2id passes (`kdf.t`).
pub const AUTH_KDF_T: std::ops::RangeInclusive<u32> = 3..=4;
/// Argon2id lanes (`kdf.p`).
pub const AUTH_KDF_P: u32 = 1;
/// Length of the prelogin salt.
pub const AUTH_SALT_BYTES: usize = 16;

const AUTH_SUBKEY_ID: u64 = 1;
const AUTH_CONTEXT: &[u8; 8] = b"mmauth01";

/// The `POST /api/auth/prelogin` answer (formats §1.1). Other fields (`v`) are ignored, as both
/// clients ignore them.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Prelogin {
    /// The Argon2id parameters; checked by [`check_params`] before any hashing.
    pub kdf: KdfParams,
    /// Standard base64 with `=` padding of exactly 16 bytes (not the URL-safe wire alphabet).
    pub salt: String,
}

/// The `kdf` object of a prelogin answer.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct KdfParams {
    /// Must be `"argon2id13"`.
    pub alg: String,
    /// Argon2id memory in KiB.
    #[serde(rename = "mKiB")]
    pub m_kib: u32,
    /// Argon2id passes.
    pub t: u32,
    /// Argon2id lanes.
    pub p: u32,
}

/// The website's `assertAuthParams` (formats §1.2): `alg == "argon2id13"`, `p == 1`,
/// `mKiB == 65536` and `t` in `3..=4`.
///
/// These are the clients' limits, not the server's (which accepts up to 256 MiB and `t = 10`).
/// The floor stops a compromised server from handing out cheap parameters that would make a
/// captured `authHash` easy to crack; the ceiling is what a phone can be asked to compute.
pub fn check_params(p: &KdfParams) -> Result<(), CryptoError> {
    if p.alg == AUTH_KDF_ALG
        && p.m_kib == AUTH_KDF_M_KIB
        && AUTH_KDF_T.contains(&p.t)
        && p.p == AUTH_KDF_P
    {
        Ok(())
    } else {
        Err(CryptoError::ParamsOutOfRange)
    }
}

/// The Argon2id output (32 bytes). It never leaves the device: only its `mmauth01` subkey
/// ([`AuthHash`]) is sent. No `Debug`, `Display` or `Clone`:
///
/// ```compile_fail,E0277
/// fn needs_debug<T: std::fmt::Debug>() {}
/// needs_debug::<memento_core::crypto::login::Stretched>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_clone<T: Clone>() {}
/// needs_clone::<memento_core::crypto::login::Stretched>();
/// ```
pub struct Stretched(SecretBytes);

impl Stretched {
    pub(crate) fn secret_bytes(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }

    /// The raw Argon2id output, for the frozen vector tests only.
    #[cfg(any(test, feature = "test-vectors"))]
    #[doc(hidden)]
    pub fn expose_bytes(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }
}

/// The login credential, sent as `authHash` to `/api/auth/login`. It is equivalent to the
/// password for signing in, so it is wiped on drop and has no `Debug`, `Display` or `Clone`:
///
/// ```compile_fail,E0277
/// fn needs_debug<T: std::fmt::Debug>() {}
/// needs_debug::<memento_core::crypto::AuthHash>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_display<T: std::fmt::Display>() {}
/// needs_display::<memento_core::crypto::AuthHash>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_clone<T: Clone>() {}
/// needs_clone::<memento_core::crypto::AuthHash>();
/// ```
///
/// (The same paths with a trait both types do have compile, so the failures above are the
/// trait bound and not a wrong path.)
///
/// ```
/// fn needs_send_sync<T: Send + Sync>() {}
/// needs_send_sync::<memento_core::crypto::AuthHash>();
/// needs_send_sync::<memento_core::crypto::login::Stretched>();
/// ```
pub struct AuthHash(SecretBytes);

impl AuthHash {
    /// The wire form: base64url without padding, 43 characters (the server requires exactly
    /// this canonical form).
    ///
    /// Encoded in constant time (`base64ct`, no table lookups indexed by the secret) into a
    /// `String` allocated at its final length, so no partial copy is left behind. It is the same
    /// libsodium URL-safe no-padding form as [`b64url_encode`](super::encoding::b64url_encode).
    ///
    /// The returned `String` is a sign-in credential: wipe it with [`zeroize::Zeroize`] (or
    /// hold it in `zeroize::Zeroizing<String>`) once the request is built.
    pub fn as_wire(&self) -> String {
        Base64UrlUnpadded::encode_string(&self.0[..])
    }
}

/// Derives the login credential for `password` from a prelogin answer (formats §1.3).
///
/// Checks the parameters first ([`check_params`], `ParamsOutOfRange`), then the salt
/// (`BadEncoding` unless canonical padded standard base64, `BadLength` unless 16 bytes), so a
/// bad answer is refused before 64 MiB is allocated. None of these errors means a wrong
/// password. `OutOfMemory` means the 64 MiB could not be allocated, and `Unavailable` that
/// Argon2id failed unexpectedly; the caller may retry either.
///
/// The password is normalised to NFKC and hashed as UTF-8. A Rust `&str` is always well-formed
/// UTF-8, but the website also refuses a password that is not well-formed UTF-16 (a lone
/// surrogate) instead of letting it become U+FFFD. **Callers that receive the password as
/// UTF-16 (Android: a Java/Kotlin `String` over JNI) must reject malformed UTF-16 before
/// converting** (strict `String::from_utf16`, never `from_utf16_lossy` or modified UTF-8
/// passed through), so two different passwords cannot give one hash (spec §6.1).
///
/// The normalised password, the Argon2id working memory and the stretched key are wiped
/// before this returns.
pub fn derive_auth_hash(password: &str, prelogin: &Prelogin) -> Result<AuthHash, CryptoError> {
    let stretched = stretch(password, prelogin)?;
    let mut auth = zeroed_secret();
    kdf_subkey_into(
        stretched.secret_bytes(),
        AUTH_SUBKEY_ID,
        AUTH_CONTEXT,
        &mut auth,
    );
    Ok(AuthHash(auth))
}

/// The Argon2id step of [`derive_auth_hash`] on its own, for the frozen vector tests only
/// (`stretchedHex`).
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub fn derive_stretched(password: &str, prelogin: &Prelogin) -> Result<Stretched, CryptoError> {
    stretch(password, prelogin)
}

fn stretch(password: &str, prelogin: &Prelogin) -> Result<Stretched, CryptoError> {
    check_params(&prelogin.kdf)?;
    let salt = b64std_decode_exact::<AUTH_SALT_BYTES>(&prelogin.salt)?;
    let params = Params::new(
        prelogin.kdf.m_kib,
        prelogin.kdf.t,
        prelogin.kdf.p,
        Some(KEY_BYTES),
    )
    .map_err(|_| CryptoError::ParamsOutOfRange)?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let pw = nfkc_utf8(password);

    // argon2's own `hash_password_into` allocates the blocks and frees them without wiping.
    // They hold password-derived state, so this owns them: one exact 64 MiB allocation (a
    // failure is an error, not an abort) wiped on drop.
    let block_count = argon2.params().block_count();
    let mut blocks: Zeroizing<Vec<Block>> = Zeroizing::new(Vec::new());
    blocks
        .try_reserve_exact(block_count)
        .map_err(|_| CryptoError::OutOfMemory)?;
    blocks.resize(block_count, Block::default());

    let mut stretched = zeroed_secret();
    argon2
        .hash_password_into_with_memory(pw.as_bytes(), &salt, &mut stretched[..], &mut blocks[..])
        .map_err(map_argon2_error)?;
    Ok(Stretched(stretched))
}

/// Maps an Argon2 failure after the parameter and salt checks have passed.
fn map_argon2_error(err: argon2::Error) -> CryptoError {
    match err {
        // The only input the checks cannot rule out: over 4 GiB of password.
        argon2::Error::PwdTooLong => CryptoError::PasswordTooLong,
        // Anything else is argon2 failing on input the checks accepted: not the user's fault,
        // so "try again" rather than a parameter or password error.
        _ => CryptoError::Unavailable,
    }
}

/// `UTF-8(password.normalize("NFKC"))` in a buffer sized exactly up front, so growing it cannot
/// reallocate and leave a copy of the password in freed memory.
fn nfkc_utf8(password: &str) -> Zeroizing<String> {
    let len = password.nfkc().map(char::len_utf8).sum();
    let mut out = Zeroizing::new(String::with_capacity(len));
    out.extend(password.nfkc());
    out
}

/// libsodium `crypto_kdf_derive_from_key(32, subkey_id, context, key)` (formats §1.3 step 4):
/// keyed BLAKE2b of an empty message with the output length 32 in the parameter block (not a
/// truncated BLAKE2b-512), salt `LE64(subkey_id) ‖ 0^8` and personalisation `context ‖ 0^8`.
///
/// Contexts in use: `mmauth01` (login) and `mminbox1` (later). The result is key material: the
/// caller wipes it.
///
/// For the frozen vector tests only: it returns the subkey by value, which leaves copies on the
/// stack. Code in this crate uses `kdf_subkey_into`, which writes into wiped storage.
#[cfg(any(test, feature = "test-vectors"))]
#[doc(hidden)]
pub fn kdf_subkey(key: &[u8; KEY_BYTES], subkey_id: u64, context: &[u8; 8]) -> [u8; KEY_BYTES] {
    let mut out = [0; KEY_BYTES];
    kdf_subkey_into(key, subkey_id, context, &mut out);
    out
}

fn kdf_subkey_into(
    key: &[u8; KEY_BYTES],
    subkey_id: u64,
    context: &[u8; 8],
    out: &mut [u8; KEY_BYTES],
) {
    // Full 16-byte salt and personalisation, so nothing depends on `blake2` zero-padding.
    let mut salt = [0; 16];
    salt[..8].copy_from_slice(&subkey_id.to_le_bytes());
    let mut personal = [0; 16];
    personal[..8].copy_from_slice(context);
    Blake2bMac::<U32>::new_with_salt_and_personal(key, &salt, &personal)
        // Fails only for a key over 64 bytes or a salt or personalisation over 16.
        .expect("32-byte key and 16-byte salt and personalisation fit BLAKE2b")
        .finalize_into(out.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nfkc_buffer_is_sized_exactly() {
        // U+FDFA expands to 18 code points (33 bytes): the capacity must already cover it.
        for password in ["", "abc", "\u{fdfa}", "Cafe\u{301} \u{fb01}le \u{2460}"] {
            let out = nfkc_utf8(password);
            assert_eq!(out.len(), out.capacity(), "{password:?}");
            assert_eq!(*out, password.nfkc().collect::<String>());
        }
    }

    #[test]
    fn unexpected_argon2_errors_mean_try_again() {
        // The only input the checks cannot rule out: over 4 GiB of password.
        assert_eq!(
            map_argon2_error(argon2::Error::PwdTooLong),
            CryptoError::PasswordTooLong
        );
        // Anything else means argon2 failed on valid input: not the user's fault.
        for err in [
            argon2::Error::MemoryTooLittle,
            argon2::Error::SaltTooShort,
            argon2::Error::OutputTooShort,
            argon2::Error::AlgorithmInvalid,
        ] {
            assert_eq!(map_argon2_error(err), CryptoError::Unavailable, "{err:?}");
        }
    }

    #[test]
    fn stretched_moves_as_a_pointer() {
        assert_eq!(size_of::<Stretched>(), size_of::<usize>());
    }
}
