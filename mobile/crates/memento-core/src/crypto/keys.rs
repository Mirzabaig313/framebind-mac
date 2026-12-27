//! 32-byte symmetric keys that wipe themselves on drop.
//!
//! The key types implement neither `Debug`, `Display` nor `Clone`, so a key cannot end up in a
//! log line or be copied by accident. The raw bytes are reachable only inside this crate,
//! through [`AccountKey::bytes_for_sealed_storage`] (for the platform's sealed storage), and,
//! for the frozen-vector tests, through the `test-vectors` feature.
//!
//! The bytes live on the heap behind a `SecretBytes` box: moving a key copies only the
//! pointer, so no copy of the key is left behind in a stack slot the move vacated. The
//! `Zeroizing` inside the box wipes the bytes before the box frees them.

use zeroize::{Zeroize, Zeroizing};

use super::fill_random;

/// Length of every symmetric key in the formats (account key, DEK).
pub const KEY_BYTES: usize = 32;

/// 32 secret bytes on the heap, wiped on drop. (`Zeroizing<Box<[u8; 32]>>` is not possible:
/// `zeroize` implements `Zeroize` for `Box<[T]>` but not for `Box<[T; N]>`.)
pub(crate) type SecretBytes = Box<Zeroizing<[u8; KEY_BYTES]>>;

/// A zeroed [`SecretBytes`] to fill in place, so the secret is never built on the stack first.
pub(crate) fn zeroed_secret() -> SecretBytes {
    Box::new(Zeroizing::new([0; KEY_BYTES]))
}

/// Moves `bytes` into a [`SecretBytes`] and wipes the argument's copy.
pub(crate) fn boxed_secret(mut bytes: [u8; KEY_BYTES]) -> SecretBytes {
    let mut secret = zeroed_secret();
    secret.copy_from_slice(&bytes);
    bytes.zeroize();
    secret
}

/// The account key: encrypts vault fields directly and wraps every per-item DEK
/// (formats §2, §5.2). The website calls it the "device key".
///
/// It has no `Debug`, so it cannot be printed:
///
/// ```compile_fail,E0277
/// fn needs_debug<T: std::fmt::Debug>() {}
/// needs_debug::<memento_core::crypto::AccountKey>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_display<T: std::fmt::Display>() {}
/// needs_display::<memento_core::crypto::AccountKey>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_clone<T: Clone>() {}
/// needs_clone::<memento_core::crypto::AccountKey>();
/// ```
///
/// (The same checks with a trait it does have compile, so the failures above are the trait
/// bound and not a wrong path.)
///
/// ```
/// fn needs_send_sync<T: Send + Sync>() {}
/// needs_send_sync::<memento_core::crypto::AccountKey>();
/// let _key = memento_core::crypto::AccountKey::from_bytes([0; 32]);
/// ```
pub struct AccountKey(SecretBytes);

impl AccountKey {
    /// Takes ownership of 32 key bytes. The caller should wipe any copy it still holds.
    pub fn from_bytes(bytes: [u8; KEY_BYTES]) -> Self {
        Self(boxed_secret(bytes))
    }

    pub(crate) fn from_secret(bytes: SecretBytes) -> Self {
        Self(bytes)
    }

    pub(crate) fn secret_bytes(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }

    /// The raw account key, **only** to put it into sealed storage (Android Keystore-wrapped)
    /// so [`from_bytes`](Self::from_bytes) can restore it in a later session (a device grant
    /// opens only once). Never log, send or persist it any other way; wipe any copy.
    pub fn bytes_for_sealed_storage(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }

    /// The raw account key bytes, for the frozen vector tests only.
    #[cfg(any(test, feature = "test-vectors"))]
    #[doc(hidden)]
    pub fn expose_bytes(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }
}

/// A per-item data encryption key (notes, prompts, attachments), stored wrapped with the
/// account key (formats §5.2).
///
/// ```compile_fail,E0277
/// fn needs_debug<T: std::fmt::Debug>() {}
/// needs_debug::<memento_core::crypto::Dek>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_display<T: std::fmt::Display>() {}
/// needs_display::<memento_core::crypto::Dek>();
/// ```
///
/// ```compile_fail,E0277
/// fn needs_clone<T: Clone>() {}
/// needs_clone::<memento_core::crypto::Dek>();
/// ```
pub struct Dek(SecretBytes);

impl Dek {
    /// A fresh random DEK from the OS generator, like the website's `randombytes_buf(32)`.
    pub fn generate() -> Self {
        let mut bytes = zeroed_secret();
        fill_random(&mut bytes[..]);
        Self(bytes)
    }

    pub(crate) fn from_secret(bytes: SecretBytes) -> Self {
        Self(bytes)
    }

    pub(crate) fn secret_bytes(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }

    /// Fixed DEK bytes, for the frozen vector tests only.
    #[cfg(any(test, feature = "test-vectors"))]
    #[doc(hidden)]
    pub fn from_bytes(bytes: [u8; KEY_BYTES]) -> Self {
        Self(boxed_secret(bytes))
    }

    /// The raw DEK bytes, for the frozen vector tests only.
    #[cfg(any(test, feature = "test-vectors"))]
    #[doc(hidden)]
    pub fn expose_bytes(&self) -> &[u8; KEY_BYTES] {
        &self.0
    }
}

/// A key that can encrypt an [`EncryptedField`](super::EncryptedField): [`AccountKey`] or
/// [`Dek`].
///
/// Sealed: only this crate implements it. The method that returns the bytes lives on a
/// supertrait, and a generic bound makes a supertrait method callable even where the trait
/// cannot be named, so the method also takes a token that only this crate can construct.
/// Other crates can use the trait as a bound but cannot read a key through it in safe code:
///
/// ```compile_fail,E0061
/// fn leak<T: memento_core::crypto::SymmetricKey>(k: &T) -> [u8; 32] {
///     *k.key_bytes()
/// }
/// ```
///
/// (The same signature without the call compiles, so the failure above is the missing token.)
///
/// ```
/// fn leak<T: memento_core::crypto::SymmetricKey>(_k: &T) -> [u8; 32] {
///     [0; 32]
/// }
/// leak(&memento_core::crypto::AccountKey::from_bytes([0; 32]));
/// ```
pub trait SymmetricKey: sealed::Sealed {}

pub(crate) mod sealed {
    use super::KEY_BYTES;

    /// Proof that the caller is inside this crate: its field is crate-private, so no other
    /// crate can build one, and no public function returns one.
    pub struct Token(pub(crate) ());

    pub trait Sealed {
        fn key_bytes(&self, _: Token) -> &[u8; KEY_BYTES];
    }
}

impl sealed::Sealed for AccountKey {
    fn key_bytes(&self, _: sealed::Token) -> &[u8; KEY_BYTES] {
        self.secret_bytes()
    }
}

impl SymmetricKey for AccountKey {}

impl sealed::Sealed for Dek {
    fn key_bytes(&self, _: sealed::Token) -> &[u8; KEY_BYTES] {
        self.secret_bytes()
    }
}

impl SymmetricKey for Dek {}

#[cfg(test)]
mod tests {
    use super::*;

    // A move copies only the box pointer, so no stray copy of the key bytes is left behind in
    // the old stack slot.
    #[test]
    fn keys_move_as_a_pointer() {
        assert_eq!(size_of::<AccountKey>(), size_of::<usize>());
        assert_eq!(size_of::<Dek>(), size_of::<usize>());
    }

    #[test]
    fn account_key_round_trips_through_sealed_storage() {
        let original = AccountKey::from_bytes([0x5a; KEY_BYTES]);
        let stored = *original.bytes_for_sealed_storage();
        assert_eq!(stored, [0x5a; KEY_BYTES]);

        // The restored key opens what the original sealed, and the other way round.
        let restored = AccountKey::from_bytes(stored);
        let field = crate::crypto::encrypt_field("secret", &original);
        assert_eq!(
            crate::crypto::decrypt_field(&field, &restored).as_deref(),
            Ok("secret")
        );
        let field = crate::crypto::encrypt_field("secret", &restored);
        assert_eq!(
            crate::crypto::decrypt_field(&field, &original).as_deref(),
            Ok("secret")
        );
    }
}
