//! JSON kept as it was received.

use crate::model::{
    ShapeError,
    any_json::read_value,
    exact_writer::{Unwritten, keeps_long_numbers, write},
    json_reader::{JsonReader, NUMBER},
};
use jiff::civil::DateTime;
use jstrict::{Number, Object, ParseErrorKind, ParseOptions, Value as Json};
use serde::{
    Deserialize,
    Serialize,
    Serializer,
    de::DeserializeOwned,
    ser::{Error, SerializeStruct},
};
use std::str::{self, FromStr, Utf8Error};

/// How deep arrays and objects may be nested.
///
/// Reading a value into a type uses some stack for every level, so an answer that nests without end would otherwise end
/// the process. No answer from CKAN comes near this depth.
const DEEPEST: usize = 128;

/// How the crate reads JSON.
const JSON: ParseOptions = ParseOptions::new().max_depth(DEEPEST);

/// Why the crate won't read a text as JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum InvalidJson {
    /// The text isn't JSON (RFC 8259).
    #[error("not valid JSON at byte {position}")]
    Syntax {
        /// The byte where the text stops being JSON. If the text ends too early, that's its length.
        position: usize,
    },
    /// The text isn't UTF-8, which JSON has to be (RFC 8259 section 8.1).
    #[error("not UTF-8")]
    Encoding(#[from] Utf8Error),
    /// Arrays and objects are nested too deeply to read safely.
    #[error("nested more than {DEEPEST} levels deep")]
    TooDeep,
}

/// A JSON value that keeps the order of its members and the spelling of its numbers.
///
/// It holds whatever has no type of its own in the crate, such as the result of a plugin's action. You can read it into
/// any type with [`read`](Self::read).
///
/// ```
/// use ckan::model::RawJson;
///
/// let json: RawJson = r#"{"station": "East", "reading": 1.50}"#.parse()?;
/// assert_eq!(json.to_string(), r#"{"station":"East","reading":1.50}"#);
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// Two values are equal if they mean the same, so `1.50` equals `1.5`, and the order of members doesn't matter. If you
/// need to tell those apart, compare the texts.
///
/// # Numbers of any length
///
/// The crate sends and prints a number as it was received, however long it is. Any other library that writes the value,
/// such as `serde_json`, only has Rust's number types: it rounds a number with more digits than an `f64` has, and fails
/// on one that's too large for an `f64`. To get a text with every digit, turn your document into a `RawJson` with
/// [`try_new`](Self::try_new):
///
/// ```
/// use ckan::model::RawJson;
///
/// let mean: RawJson = r#"{"mean": 21.6666666666666667}"#.parse()?;
/// assert_eq!(
///     serde_json::to_string(&mean)?,
///     r#"{"mean":21.666666666666668}"#
/// );
/// assert_eq!(
///     RawJson::try_new(&[mean])?.to_string(),
///     r#"[{"mean":21.6666666666666667}]"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display, Deserialize)]
#[serde(transparent)]
pub struct RawJson(#[serde(deserialize_with = "read_value")] Json);

/// A value can't be written as JSON, such as a map whose keys aren't texts, or a document that has a field twice.
///
/// The JSON library's error type isn't part of the crate's API.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct UnwritableError(#[from] Unwritten);

impl RawJson {
    /// Writes a value of your own as JSON.
    ///
    /// ```
    /// use ckan::model::RawJson;
    ///
    /// let json = RawJson::try_new(&[1, 2])?;
    /// assert_eq!(json.to_string(), "[1,2]");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`UnwritableError`] when the value can't be written as JSON.
    pub fn try_new<T: Serialize + ?Sized>(value: &T) -> Result<RawJson, UnwritableError> {
        Ok(RawJson(write(value)?))
    }

    /// Reads the value into a type of your own.
    ///
    /// ```
    /// use ckan::model::RawJson;
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize)]
    /// struct Reading {
    ///     station: String,
    /// }
    ///
    /// let json: RawJson = r#"{"station": "East"}"#.parse()?;
    /// let reading: Reading = json.read()?;
    /// assert_eq!(reading.station, "East");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// A number too long for its field in `T` is rounded, as with any JSON library.
    ///
    /// # Errors
    ///
    /// Returns [`ShapeError`] when the value doesn't have the shape `T` expects.
    pub fn read<T: DeserializeOwned>(self) -> Result<T, ShapeError> {
        Ok(T::deserialize(JsonReader::rounding(&self.0))?)
    }

    /// Reads the value into a type of the crate. Its fields that hold any JSON get every number as it was received.
    pub(crate) fn read_exactly<T: DeserializeOwned>(self) -> Result<T, ShapeError> {
        Ok(T::deserialize(JsonReader::exact(&self.0))?)
    }

    /// Reads the JSON a site sent.
    #[cfg(feature = "http")]
    pub(crate) fn from_bytes(bytes: &[u8]) -> Result<RawJson, InvalidJson> {
        str::from_utf8(bytes)?.parse()
    }

    /// Wraps a value that's part of a larger one.
    pub(crate) const fn from_json(json: Json) -> RawJson {
        RawJson(json)
    }

    /// Takes the value out.
    pub(crate) fn into_json(self) -> Json {
        self.0
    }
}

// No derive can write a number for a serializer that has no type for it.
impl Serialize for RawJson {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Written(&self.0).serialize(serializer)
    }
}

/// A value in a form that any serializer can write.
struct Written<'a>(&'a Json);

// There's no derive for this: the value belongs to the JSON library, whose own `Serialize` fails on a long number with
// every serializer but its own.
impl Serialize for Written<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Json::Object(members) => write_members(members, serializer),
            Json::Array(items) => serializer.collect_seq(items.iter().map(Written)),
            Json::Number(number) if is_long(number) => write_long(number, serializer),
            plain @ (Json::Null | Json::Bool(_) | Json::Number(_) | Json::String(_)) => plain.serialize(serializer),
        }
    }
}

/// Writes an object in a way that any serializer can handle.
pub(super) fn write_members<S: Serializer>(members: &Object, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_map(members.iter().map(|(name, value)| (name, Written(value))))
}

/// Writes a number that fits none of Rust's number types: as its text for the crate, and rounded for anyone else.
fn write_long<S: Serializer>(number: &Number, serializer: S) -> Result<S::Ok, S::Error> {
    if keeps_long_numbers::<S>() {
        let mut exact = serializer.serialize_struct(NUMBER, 1)?;
        exact.serialize_field(NUMBER, number.as_str())?;
        exact.end()
    } else if let Some(rounded) = number.to_f64_rounded() {
        serializer.serialize_f64(rounded)
    } else {
        Err(S::Error::custom("a number is too large for this format"))
    }
}

/// Whether the number fits none of Rust's number types.
fn is_long(number: &Number) -> bool {
    let text = number.as_str();
    number.to_f64().is_none() && text.parse::<i128>().is_err() && text.parse::<u128>().is_err()
}

/// Lets a setter that takes any JSON take plain values too.
macro_rules! from_plain {
    ($($plain:ty),*) => {
        $(
            // There's no derive for this: the JSON library makes the value.
            impl From<$plain> for RawJson {
                fn from(value: $plain) -> RawJson {
                    RawJson(value.into())
                }
            }
        )*
    };
}

from_plain!(&str, String, bool, i32, i64, u32, u64);

// There's no derive for this: the JSON library makes the value.
impl From<&String> for RawJson {
    fn from(text: &String) -> RawJson {
        RawJson::from(text.as_str())
    }
}

// There's no derive for this: JSON has no number for infinity or NaN. They become `null`, as with any JSON library.
impl From<f64> for RawJson {
    fn from(value: f64) -> RawJson {
        RawJson(Json::try_from(value).unwrap_or_default())
    }
}

// There's no derive for this: we write the time the way CKAN does, so that comparing it with the site's text works. It
// has six digits for the fraction of a second, or none when there's no fraction.
impl From<DateTime> for RawJson {
    fn from(time: DateTime) -> RawJson {
        let format = if time.subsec_nanosecond() == 0 {
            "%Y-%m-%dT%H:%M:%S"
        } else {
            "%Y-%m-%dT%H:%M:%S%.6f"
        };
        RawJson::from(time.strftime(format).to_string())
    }
}

// No derive can parse text into the wrapped value.
impl FromStr for RawJson {
    type Err = InvalidJson;

    fn from_str(text: &str) -> Result<RawJson, InvalidJson> {
        JSON.parse_value(text).map(RawJson).map_err(|error| {
            if error.kind() == ParseErrorKind::DepthLimit {
                InvalidJson::TooDeep
            } else {
                InvalidJson::Syntax {
                    position: error.location().span().start(),
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{InvalidJson, RawJson, raw_json::DEEPEST};
    use jiff::civil::DateTime;

    #[test]
    fn a_value_keeps_the_order_of_its_members_and_the_spelling_of_its_numbers() {
        let text = r#"{"z":1.50,"a":[12345678901234567890123,1e3],"m":null}"#;
        assert_eq!(text.parse::<RawJson>().unwrap().to_string(), text);
    }

    #[test]
    fn a_floating_point_number_is_written_with_the_digits_it_needs() {
        for (number, text) in [(0.1, "0.1"), (-2.5e-7, "-2.5e-7"), (3.0, "3"), (f64::NAN, "null"), (f64::INFINITY, "null")] {
            assert_eq!(RawJson::from(number).to_string(), text);
        }
    }

    #[test]
    fn a_time_is_written_as_ckan_writes_it() {
        for text in ["2025-01-02T03:04:05", "2025-01-02T03:04:05.038540", "2025-01-02T03:04:05.000001"] {
            let time: DateTime = text.parse().unwrap();
            assert_eq!(RawJson::from(time).to_string(), format!("\"{text}\""));
        }
    }

    #[test]
    fn a_text_that_is_not_json_is_refused_where_it_stops_being_json() {
        assert_eq!("[1, 2,]".parse::<RawJson>(), Err(InvalidJson::Syntax { position: 6 }));
        assert_eq!(r#"{"help": "htt"#.parse::<RawJson>(), Err(InvalidJson::Syntax { position: 13 }));
    }

    #[test]
    fn a_value_is_read_down_to_the_deepest_level_and_refused_below_it() {
        let nested = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        assert!(nested(DEEPEST).parse::<RawJson>().is_ok());
        assert_eq!(nested(DEEPEST + 1).parse::<RawJson>(), Err(InvalidJson::TooDeep));
        assert_eq!("[".repeat(1_000_000).parse::<RawJson>(), Err(InvalidJson::TooDeep));
    }

    #[test]
    fn brackets_in_a_text_are_no_nesting() {
        let text = format!(r#"["\"{}","\\",[]]"#, "[".repeat(1000));
        assert_eq!(text.parse::<RawJson>().unwrap().to_string(), text);
    }

    #[test]
    fn another_library_writes_every_number_as_a_number() {
        let numbers = "[21.6666666666666667,-1.00000000000000000001,18446744073709551616,1.5,7,0.1]";
        let json: RawJson = numbers.parse().unwrap();
        assert_eq!(
            serde_json::to_string(&json).unwrap(),
            "[21.666666666666668,-1.0,18446744073709551616,1.5,7,0.1]"
        );
        assert!(serde_json::to_string(&"1e400".parse::<RawJson>().unwrap()).is_err());
    }

    #[test]
    fn a_value_is_equal_to_another_that_means_the_same() {
        let json = |text: &str| text.parse::<RawJson>().unwrap();
        assert_eq!(json(r#"{"a":1.50,"b":[1,2]}"#), json(r#"{"b":[1,2],"a":1.5}"#));
        assert_ne!(json("[1,2]"), json("[2,1]"));
        assert_ne!(json("0.1"), json("0.10000000000000000001"));
    }

    #[test]
    fn a_value_of_another_shape_is_not_read() {
        let json: RawJson = r#"{"count": "many"}"#.parse().unwrap();
        assert!(json.read::<Vec<u8>>().is_err());
    }
}
