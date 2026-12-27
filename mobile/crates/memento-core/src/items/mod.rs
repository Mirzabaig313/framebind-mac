//! Item formats on the wire (formats §6): note envelopes, AI prompt text and vault field values,
//! with the website's rules for legacy plaintext and data that does not decrypt.
//!
//! Links carry no crypto (plaintext by design, formats §6.4), so they have nothing here.
//!
//! Plaintext comes back in `zeroize::Zeroizing<String>`, which wipes the string's whole buffer
//! when it is dropped. Callers still own every copy they make: a `String` cloned out of it, a
//! UI text buffer or a JNI string is not wiped by this crate, so keep plaintext in
//! `Zeroizing` for as long as possible and drop it as soon as it is no longer shown or edited.

use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::de::{self, DeserializeSeed, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::value::RawValue;

use crate::crypto::field::FIELD_NONCE_BYTES;
use crate::crypto::fill_random;

pub mod note;
pub mod prompt;
pub mod vault;

pub use note::{NoteBody, NoteEnvelope, NoteOpen, open_note, seal_new_note, seal_note_edit};
pub use prompt::{PromptText, open_prompt, seal_prompt};
pub use vault::{VaultValue, open_vault_value, seal_vault_value};

/// A fresh random XChaCha20-Poly1305 / XSalsa20-Poly1305 nonce (both are 24 bytes).
fn random_nonce() -> [u8; FIELD_NONCE_BYTES] {
    let mut nonce = [0; FIELD_NONCE_BYTES];
    fill_random(&mut nonce);
    nonce
}

/// JavaScript truthiness of one JSON value, read from its raw text (as `serde_json` captures it,
/// with no surrounding whitespace): `null`, `false`, `0` (any spelling) and `""` are falsy;
/// `true`, every other number and string, and every object and array (even empty) are truthy.
fn is_truthy(value: &RawValue) -> bool {
    let text = value.get();
    match text.as_bytes().first() {
        Some(b'n' | b'f') | None => false,
        Some(b't' | b'[' | b'{') => true,
        // `""` is the only spelling of the empty string.
        Some(b'"') => text != "\"\"",
        // A JSON number; `0`, `-0`, `0.0` and `0e5` are zero. JSON has no NaN, and an
        // overflowing exponent is infinite, which is truthy as in JavaScript.
        Some(_) => text.parse::<f64>().is_ok_and(|n| n != 0.0),
    }
}

/// Parses `json` as a JSON object and returns the raw values of the fields `names`, borrowed
/// from `json`; `None` if `json` is not valid JSON or not an object. A repeated key takes its
/// last value, as `JSON.parse` does.
///
/// Every other field is skipped without being copied into an owned value (`serde_json` only
/// unescapes a key with escapes into its own reused scratch buffer), so this can look at text that may turn
/// out to be legacy plaintext (a prompt or vault value stored before encryption) without
/// leaving copies of it in unwiped memory. The fields in `names` are copied only by callers
/// that go on to treat them as an envelope.
fn probe_object<'a, const N: usize>(
    json: &'a str,
    names: [&'static str; N],
) -> Option<[Option<&'a RawValue>; N]> {
    let mut deserializer = serde_json::Deserializer::from_str(json);
    let fields = deserializer.deserialize_map(ProbeVisitor { names }).ok()?;
    // Only whitespace may follow, as in `JSON.parse`.
    deserializer.end().ok()?;
    Some(fields)
}

struct ProbeVisitor<const N: usize> {
    names: [&'static str; N],
}

impl<'de, const N: usize> Visitor<'de> for ProbeVisitor<N> {
    type Value = [Option<&'de RawValue>; N];

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
        let mut fields = [None; N];
        while let Some(index) = map.next_key_seed(KeyIndex(&self.names))? {
            match index {
                Some(index) => fields[index] = Some(map.next_value::<&'de RawValue>()?),
                None => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(fields)
    }
}

/// Reads an object key and returns its position in the list of names, without keeping a copy.
struct KeyIndex<'n>(&'n [&'static str]);

impl<'de> DeserializeSeed<'de> for KeyIndex<'_> {
    type Value = Option<usize>;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Self::Value, D::Error> {
        deserializer.deserialize_str(self)
    }
}

impl<'de> Visitor<'de> for KeyIndex<'_> {
    type Value = Option<usize>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an object key")
    }

    fn visit_str<E: de::Error>(self, key: &str) -> Result<Self::Value, E> {
        Ok(self.0.iter().position(|name| *name == key))
    }
}

/// `t` as JavaScript's `Date.prototype.toISOString()` writes it: `YYYY-MM-DDTHH:mm:ss.sssZ` in
/// UTC, truncated to the millisecond (a JS `Date` holds whole milliseconds). Years outside
/// 0..=9999 use JavaScript's expanded form, `+YYYYYY` / `-YYYYYY`.
///
/// Use it for a note envelope's `createdAt` / `updatedAt` (`now_iso` in [`seal_new_note`] and
/// [`seal_note_edit`]).
pub fn iso_millis(t: SystemTime) -> String {
    // Milliseconds since the epoch, floored (so 1 µs before the epoch is -1 ms, as in JS).
    let millis: i128 = match t.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_millis() as i128,
        Err(before) => {
            let before: Duration = before.duration();
            let whole = before.as_millis() as i128;
            let rounds_down = !before.as_nanos().is_multiple_of(1_000_000);
            -whole - i128::from(rounds_down)
        }
    };
    let days = millis.div_euclid(86_400_000);
    let ms_of_day = millis.rem_euclid(86_400_000);
    let (year, month, day) = civil_from_days(days);
    let (hour, minute) = (ms_of_day / 3_600_000, ms_of_day / 60_000 % 60);
    let (second, milli) = (ms_of_day / 1000 % 60, ms_of_day % 1000);
    let year = match year {
        0..=9999 => format!("{year:04}"),
        _ if year > 0 => format!("+{year:06}"),
        _ => format!("-{:06}", -year),
    };
    format!("{year}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{milli:03}Z")
}

/// Proleptic Gregorian (year, month 1..=12, day 1..=31) of `days` since 1970-01-01. Howard
/// Hinnant's `civil_from_days` (public domain), on eras of 400 years.
fn civil_from_days(days: i128) -> (i128, i128, i128) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097); // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11], March-based
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i128::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_millis(ms: i64) -> SystemTime {
        let magnitude = Duration::from_millis(ms.unsigned_abs());
        if ms >= 0 {
            UNIX_EPOCH + magnitude
        } else {
            UNIX_EPOCH - magnitude
        }
    }

    #[test]
    fn iso_millis_matches_javascript_to_iso_string() {
        // Each pair is (`Date.UTC(...)` milliseconds, `new Date(ms).toISOString()` in JS).
        for (ms, iso) in [
            (0, "1970-01-01T00:00:00.000Z"),
            (-1, "1969-12-31T23:59:59.999Z"),
            (1_709_210_096_789, "2024-02-29T12:34:56.789Z"), // leap day
            (951_782_400_001, "2000-02-29T00:00:00.001Z"),   // leap day, century divisible by 400
            (4_107_542_400_000, "2100-03-01T00:00:00.000Z"), // 2100 is not a leap year
            (4_102_444_799_999, "2099-12-31T23:59:59.999Z"),
            (1_794_218_730_250, "2026-11-09T10:05:30.250Z"), // the note fixtures' updatedAt
            (-14_182_940_000, "1969-07-20T20:17:40.000Z"),
            (-2_208_988_800_000, "1900-01-01T00:00:00.000Z"),
            (253_402_300_800_000, "+010000-01-01T00:00:00.000Z"),
            (-62_198_841_600_000, "-000002-12-31T00:00:00.000Z"),
        ] {
            assert_eq!(iso_millis(at_millis(ms)), iso, "{ms}");
        }
    }

    #[test]
    fn iso_millis_truncates_below_a_millisecond() {
        let t = UNIX_EPOCH + Duration::new(1_709_210_096, 789_999_999);
        assert_eq!(iso_millis(t), "2024-02-29T12:34:56.789Z");
        // Before the epoch a fraction floors towards the past, like `Math.floor`.
        let t = UNIX_EPOCH - Duration::from_nanos(1);
        assert_eq!(iso_millis(t), "1969-12-31T23:59:59.999Z");
        let t = UNIX_EPOCH - Duration::from_nanos(1_000_001);
        assert_eq!(iso_millis(t), "1969-12-31T23:59:59.998Z");
    }
}
