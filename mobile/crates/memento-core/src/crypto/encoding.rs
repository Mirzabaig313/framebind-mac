//! Base64 exactly as the clients use it.
//!
//! Wire fields use libsodium's default variant, URL-safe without padding (formats §5). Its
//! decoder is strict: no padding, no whitespace, no characters outside `[A-Za-z0-9_-]`, no
//! length of 1 mod 4, and no non-zero trailing bits. The `base64` engines below are configured
//! the same way; the round-trip check makes the canonical form explicit rather than relying on
//! engine defaults alone.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

use super::CryptoError;

/// libsodium `to_base64` with the default variant: URL-safe alphabet, no padding.
pub fn b64url_encode(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// libsodium `from_base64` with the default variant, as every client decodes an item's wire
/// fields. Like libsodium, `""` decodes to zero bytes.
pub fn b64url_decode(s: &str) -> Result<Vec<u8>, CryptoError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(s)
        .map_err(|_| CryptoError::BadEncoding)?;
    if b64url_encode(&bytes) != s {
        return Err(CryptoError::BadEncoding);
    }
    Ok(bytes)
}

/// The stricter decoder for signed-protocol fields (the website's `decodeCanonicalBase64`,
/// `device-authorization.ts`): non-empty, accepted by [`b64url_decode`], exactly
/// `expected_len` bytes. Never trims.
pub fn b64url_decode_canonical(s: &str, expected_len: usize) -> Result<Vec<u8>, CryptoError> {
    if s.is_empty() {
        return Err(CryptoError::BadEncoding);
    }
    let bytes = b64url_decode(s)?;
    if bytes.len() != expected_len {
        return Err(CryptoError::BadLength);
    }
    Ok(bytes)
}

/// JavaScript `String.prototype.trim()`: strips the ECMAScript WhiteSpace and LineTerminator
/// code points from both ends. Unlike Rust's [`str::trim`] it strips U+FEFF and keeps U+0085.
/// Use it wherever the website trims before decoding (the sealed grant's open path).
pub(crate) fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_whitespace)
}

/// ECMAScript WhiteSpace (TAB, VT, FF, ZWNBSP, any `Zs`) and LineTerminator (LF, CR, LS, PS).
/// Listed explicitly so it does not follow Rust's Unicode `White_Space`, which adds U+0085 and
/// lacks U+FEFF.
fn is_js_whitespace(c: char) -> bool {
    // TAB, LF, VT, FF, CR, SPACE, NO-BREAK SPACE.
    matches!(c, '\u{9}'..='\u{d}' | ' ' | '\u{a0}')
        // EN QUAD ..= HAIR SPACE (Zs), one range.
        || matches!(c, '\u{2000}'..='\u{200a}')
        // OGHAM SPACE MARK, LS, PS, NARROW NBSP, MEDIUM MATH SPACE, IDEOGRAPHIC SPACE, ZWNBSP.
        || matches!(
            c,
            '\u{1680}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
        )
}

/// Standard base64 with canonical `=` padding that must decode to exactly `N` bytes: the
/// prelogin `salt` (formats §1.1; the website checks `^[A-Za-z0-9+/]{22}==$` for 16 bytes).
pub fn b64std_decode_exact<const N: usize>(s: &str) -> Result<[u8; N], CryptoError> {
    let bytes = STANDARD.decode(s).map_err(|_| CryptoError::BadEncoding)?;
    if STANDARD.encode(&bytes) != s {
        return Err(CryptoError::BadEncoding);
    }
    bytes.try_into().map_err(|_| CryptoError::BadLength)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The formats doc's prelogin example; it is the auth-hash vectors' salt.
    const SALT_B64: &str = "o/HAfludLkhh8MO32V4qFA==";
    const SALT: [u8; 16] = [
        0xa3, 0xf1, 0xc0, 0x7e, 0x5b, 0x9d, 0x2e, 0x48, 0x61, 0xf0, 0xc3, 0xb7, 0xd9, 0x5e, 0x2a,
        0x14,
    ];

    #[test]
    fn std_decode_accepts_the_prelogin_salt() {
        assert_eq!(b64std_decode_exact::<16>(SALT_B64), Ok(SALT));
    }

    #[test]
    fn std_decode_rejects_anything_but_canonical_padded_standard_base64() {
        for bad in [
            "o/HAfludLkhh8MO32V4qFA",    // no padding
            "o/HAfludLkhh8MO32V4qFA=",   // short padding
            "o/HAfludLkhh8MO32V4qFA===", // extra padding
            "o_HAfludLkhh8MO32V4qFA==",  // URL-safe alphabet
            " o/HAfludLkhh8MO32V4qFA==", // whitespace
            "o/HAfludLkhh8MO32V4qFA==\n",
            "o/HAfludLkhh8MO32V4qFB==", // non-zero trailing bits
        ] {
            assert_eq!(
                b64std_decode_exact::<16>(bad),
                Err(CryptoError::BadEncoding),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn std_decode_rejects_the_wrong_length() {
        assert_eq!(
            b64std_decode_exact::<15>(SALT_B64),
            Err(CryptoError::BadLength)
        );
        assert_eq!(
            b64std_decode_exact::<17>(SALT_B64),
            Err(CryptoError::BadLength)
        );
        assert_eq!(
            b64std_decode_exact::<16>("AAAA"),
            Err(CryptoError::BadLength)
        );
        // Valid base64 of zero bytes.
        assert_eq!(b64std_decode_exact::<16>(""), Err(CryptoError::BadLength));
    }

    #[test]
    fn js_trim_matches_javascript_string_trim() {
        // Each pair is (input, what `input.trim()` returns in JavaScript).
        for (input, trimmed) in [
            ("", ""),
            ("abc", "abc"),
            (" \t\n\r\u{b}\u{c}abc \t\n\r", "abc"),
            ("\u{feff}abc\u{feff}", "abc"), // BOM: JS trims it, Rust's trim does not
            ("\u{a0}abc\u{a0}", "abc"),     // NO-BREAK SPACE
            ("\u{85}abc\u{85}", "\u{85}abc\u{85}"), // NEL: Rust trims it, JS does not
            (
                "\u{1680}\u{2000}\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}abc",
                "abc",
            ),
            ("\u{200b}abc", "\u{200b}abc"), // ZERO WIDTH SPACE is not whitespace in JS
            ("\u{180e}abc", "\u{180e}abc"), // MONGOLIAN VOWEL SEPARATOR: not Zs since Unicode 6.3
            ("a b\u{feff}c", "a b\u{feff}c"), // inner whitespace stays
            (" \u{feff}\u{a0}\n", ""),
        ] {
            assert_eq!(js_trim(input), trimmed, "{input:?}");
        }
    }

    #[test]
    fn canonical_decode_reports_length_and_encoding_separately() {
        assert_eq!(b64url_decode_canonical("AQID", 3), Ok(vec![1, 2, 3]));
        assert_eq!(
            b64url_decode_canonical("AQID", 4),
            Err(CryptoError::BadLength)
        );
        assert_eq!(
            b64url_decode_canonical("", 0),
            Err(CryptoError::BadEncoding)
        );
        assert_eq!(
            b64url_decode_canonical("AQ==", 1),
            Err(CryptoError::BadEncoding)
        );
    }
}
