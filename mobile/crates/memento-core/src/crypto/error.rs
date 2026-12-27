use std::fmt;

/// Why a crypto operation failed. Variants carry no key, plaintext or input data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptoError {
    /// Not the expected base64 (wrong alphabet, padding, whitespace, non-canonical bits).
    BadEncoding,
    /// Decoded to the wrong number of bytes (nonce, key, wrapped DEK).
    BadLength,
    /// An `EncryptedField` whose `version` is not `"v2"`.
    UnsupportedVersion,
    /// Authentication failed: wrong key or tampered data.
    Decrypt,
    /// Authenticated, but the plaintext is not valid UTF-8.
    BadUtf8,
    /// Key-derivation parameters outside what the clients accept.
    ParamsOutOfRange,
    /// The key derivation's working memory (64 MiB for the login hash) could not be allocated.
    /// Never a wrong password: the caller may retry (the website's "memory" failure).
    OutOfMemory,
    /// The operation could not run on this device right now (an unexpected failure inside a
    /// primitive, not bad input). Never a wrong password: the caller may retry (the website's
    /// `AuthHashUnavailableError`, "try again").
    Unavailable,
    /// The password is longer than Argon2id accepts (over 4 GiB of UTF-8 after NFKC). Never a
    /// wrong password.
    PasswordTooLong,
    /// A wrapped DEK with no `':'` between its ciphertext and its nonce.
    MissingSeparator,
    /// A device grant opened, but the key inside does not derive the account signing public key
    /// the server reported: it is not this account's key. The key is wiped, never returned.
    SigningKeyMismatch,
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadEncoding => f.write_str("invalid base64 encoding"),
            Self::BadLength => f.write_str("decoded value has the wrong length"),
            Self::UnsupportedVersion => f.write_str("unsupported encryption version"),
            Self::Decrypt => f.write_str("decryption failed: invalid key or corrupted data"),
            Self::BadUtf8 => f.write_str("decrypted data is not valid UTF-8"),
            Self::ParamsOutOfRange => f.write_str("key-derivation parameters out of range"),
            Self::OutOfMemory => f.write_str("not enough memory for the key derivation"),
            Self::Unavailable => {
                f.write_str("could not run the operation on this device; try again")
            }
            Self::PasswordTooLong => f.write_str("password too long"),
            Self::MissingSeparator => f.write_str("wrapped DEK has no ':' separator"),
            Self::SigningKeyMismatch => {
                f.write_str("the received account key does not match the account signing key")
            }
        }
    }
}

impl std::error::Error for CryptoError {}
