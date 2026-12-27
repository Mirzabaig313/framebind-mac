use std::borrow::Cow;
use std::fmt;

use serde::Deserialize;
use serde::de::{self, Deserializer, Visitor};

use super::{MAX_FIELDS, MAX_PATH_LEN};

/// The parts of an error body the mapping reads. Every other field (`msg`, `value`, `current`)
/// is skipped without being copied, and a field of an unexpected type reads as absent, so one
/// odd field never hides the others (a `code` survives a malformed `details`).
#[derive(Default, Deserialize)]
pub(super) struct ErrorBody<'a> {
    #[serde(default, borrow)]
    pub(super) code: LenientStr<'a>,
    #[serde(default, borrow)]
    pub(super) error: LenientStr<'a>,
    #[serde(default, borrow, rename = "existingId")]
    pub(super) existing_id: LenientStr<'a>,
    #[serde(default)]
    pub(super) details: DetailPaths,
}

/// Visitor methods for the JSON scalars a lenient visitor does not want: each reads as
/// `$absent`.
macro_rules! scalars_read_as {
    ($absent:expr) => {
        fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
            Ok($absent)
        }

        fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
            Ok($absent)
        }

        fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
            Ok($absent)
        }

        fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
            Ok($absent)
        }

        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok($absent)
        }
    };
}

/// Skips the rest of an array without copying it.
fn skip_seq<'de, A: de::SeqAccess<'de>>(mut seq: A) -> Result<(), A::Error> {
    while seq.next_element::<de::IgnoredAny>()?.is_some() {}
    Ok(())
}

/// Skips the rest of an object without copying it.
fn skip_map<'de, A: de::MapAccess<'de>>(mut map: A) -> Result<(), A::Error> {
    while map
        .next_entry::<de::IgnoredAny, de::IgnoredAny>()?
        .is_some()
    {}
    Ok(())
}

/// A JSON string, or `None` for any other JSON value (which is skipped, not copied).
#[derive(Default)]
pub(super) struct LenientStr<'a>(pub(super) Option<Cow<'a, str>>);

impl<'de: 'a, 'a> Deserialize<'de> for LenientStr<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visit;

        impl<'de> Visitor<'de> for Visit {
            type Value = LenientStr<'de>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("any JSON value")
            }

            fn visit_borrowed_str<E: de::Error>(self, v: &'de str) -> Result<Self::Value, E> {
                Ok(LenientStr(Some(Cow::Borrowed(v))))
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(LenientStr(Some(Cow::Owned(v.to_owned()))))
            }

            scalars_read_as!(LenientStr(None));

            fn visit_seq<A: de::SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                skip_seq(seq).map(|()| LenientStr(None))
            }

            fn visit_map<A: de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                skip_map(map).map(|()| LenientStr(None))
            }
        }

        deserializer.deserialize_any(Visit)
    }
}

/// The kept `details[].path` values of a validation error: at most [`MAX_FIELDS`], each
/// path-shaped (see [`kept_path`]). A `details` that is not an array, an entry that is not an
/// object and a `path` that is not a string are skipped.
#[derive(Default)]
pub(super) struct DetailPaths(pub(super) Vec<String>);

impl<'de> Deserialize<'de> for DetailPaths {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visit;

        impl<'de> Visitor<'de> for Visit {
            type Value = DetailPaths;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("any JSON value")
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(DetailPaths::default())
            }

            scalars_read_as!(DetailPaths::default());

            fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut paths = Vec::new();
                while let Some(DetailPath(path)) = seq.next_element()? {
                    if paths.len() < MAX_FIELDS
                        && let Some(path) = path.as_deref().and_then(kept_path)
                    {
                        paths.push(path);
                    }
                }
                Ok(DetailPaths(paths))
            }

            fn visit_map<A: de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                skip_map(map).map(|()| DetailPaths::default())
            }
        }

        deserializer.deserialize_any(Visit)
    }
}

/// The `path` of one `details` entry, or `None` when the entry is not an object or its `path`
/// is not a string.
struct DetailPath<'a>(Option<Cow<'a, str>>);

impl<'de: 'a, 'a> Deserialize<'de> for DetailPath<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visit;

        impl<'de> Visitor<'de> for Visit {
            type Value = DetailPath<'de>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("any JSON value")
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(DetailPath(None))
            }

            scalars_read_as!(DetailPath(None));

            fn visit_seq<A: de::SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                skip_seq(seq).map(|()| DetailPath(None))
            }

            fn visit_map<A: de::MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut path = None;
                // Keys are field names (`type`, `msg`, `path`, `location`, `value`), not data.
                while let Some(key) = map.next_key::<Cow<'de, str>>()? {
                    if key == "path" {
                        path = map.next_value::<LenientStr<'de>>()?.0;
                    } else {
                        map.next_value::<de::IgnoredAny>()?;
                    }
                }
                Ok(DetailPath(path))
            }
        }

        deserializer.deserialize_any(Visit)
    }
}

/// A request field path such as `email`, `items[0].title` or `meta.tags`; anything else
/// (empty, over [`MAX_PATH_LEN`] bytes, other characters) is not kept.
fn kept_path(path: &str) -> Option<String> {
    let shaped = !path.is_empty()
        && path.len() <= MAX_PATH_LEN
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'[' | b']' | b'-'));
    shaped.then(|| path.to_owned())
}

/// `<Thing> not found`: one to four words of ASCII letters, then ` not found`.
pub(super) fn is_thing_not_found(message: &str) -> bool {
    message.strip_suffix(" not found").is_some_and(|thing| {
        !thing.is_empty()
            && thing.len() <= 40
            && thing.split(' ').count() <= 4
            && thing
                .split(' ')
                .all(|word| !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphabetic()))
    })
}

/// A backend error code is a constant like `RESET_EXECUTING`; anything else is not kept.
pub(super) fn kept_code(code: &str) -> Option<String> {
    let shaped = !code.is_empty()
        && code.len() <= 64
        && code
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
    shaped.then(|| code.to_owned())
}

/// A MongoDB object id (or any short id-shaped string); anything else is not kept.
pub(super) fn kept_id(id: &str) -> Option<String> {
    let shaped = !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    shaped.then(|| id.to_owned())
}
