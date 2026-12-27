//! Reads JSON into a type.

use jstrict::{Error as JsonError, Number, Object, Value as Json, iter::ObjectIter};
use serde::{
    Deserializer,
    de::{
        DeserializeSeed,
        Error,
        Expected,
        IntoDeserializer,
        MapAccess,
        SeqAccess,
        Unexpected,
        Visitor,
        value::{MapAccessDeserializer, MapDeserializer},
    },
    forward_to_deserialize_any,
};
use std::{fmt::Display, iter::Enumerate, slice::Iter};

/// The name of the member that carries a number kept as text, which the crate's types read back as that number.
/// `serde_json` uses the same name for the same purpose.
pub(super) const NUMBER: &str = "$serde_json::private::Number";

/// Reads a value into a type.
///
/// A field with a number type gets that number. It's the fields that take any JSON that need a reader of our own: the
/// JSON library's deserializer gives them an `f64`, so `1.50` arrives as `1.5`, and a number with more digits than an
/// `f64` has is an error.
#[derive(Clone, Copy)]
pub(super) struct JsonReader<'j> {
    /// The value.
    json: &'j Json,
    /// What a field that takes any JSON gets for a number that fits no 64-bit integer.
    numbers: Numbers,
}

/// What a field that takes any JSON gets for a number that fits no 64-bit integer.
#[derive(Clone, Copy)]
enum Numbers {
    /// Its text, in a member named [`NUMBER`].
    Exact,
    /// The nearest `f64`, or `null` if it's too large for one.
    Rounded,
}

impl<'j> JsonReader<'j> {
    /// Starts to read one of the crate's own types. Plugin fields and the values of a table are kept in fields that take
    /// any JSON, and those get every number as it was received.
    ///
    /// A type that takes any JSON through another library would get an object instead of the number, and so would a
    /// number in an untagged enum.
    pub(super) const fn exact(json: &'j Json) -> JsonReader<'j> {
        JsonReader { json, numbers: Numbers::Exact }
    }

    /// Starts to read a caller's type, which may take any JSON through another library, such as `serde_json`.
    pub(super) const fn rounding(json: &'j Json) -> JsonReader<'j> {
        JsonReader {
            json,
            numbers: Numbers::Rounded,
        }
    }

    /// Starts to read a value inside this one, in the same way.
    const fn part(self, json: &'j Json) -> JsonReader<'j> {
        JsonReader { json, ..self }
    }

    /// Returns the members of this value, which is an object.
    fn members(self, members: &'j Object) -> Members<'j> {
        Members {
            object: self,
            rest: members.iter(),
            current: None,
        }
    }

    /// Hands a number to a field that takes any JSON.
    fn read_number<V: Visitor<'j>>(self, number: &'j Number, visitor: V) -> Result<V::Value, UnreadableError> {
        let text = number.as_str();
        // We go by the text and not by the value, because `1e3` is an integer too, and it would lose its spelling.
        match (text.parse(), text.parse(), self.numbers) {
            (Ok(number), _, _) => visitor.visit_u64(number),
            (Err(_), Ok(number), _) => visitor.visit_i64(number),
            (Err(_), Err(_), Numbers::Exact) => visitor.visit_map(MapDeserializer::new([(NUMBER, text)].into_iter())),
            (Err(_), Err(_), Numbers::Rounded) => match number.to_f64_rounded() {
                Some(rounded) => visitor.visit_f64(rounded),
                None => visitor.visit_unit(),
            },
        }
    }
}

/// Why a value can't be read, and where in it.
///
/// If a value is of the wrong kind, the error names that kind but doesn't show the value, because it can be a token or
/// a password.
#[derive(Debug, Clone, thiserror::Error)]
#[error("{}{fault}", if path.is_empty() { String::new() } else { format!("{path}: ") })]
pub(super) struct UnreadableError {
    /// Where the fault is, such as `results[1].title`, or an empty text if it's the value itself.
    path: String,
    /// The member with the fault, if the value is an object.
    member: Option<String>,
    /// What's wrong, in the words of `serde`, whose errors are texts.
    fault: String,
}

impl UnreadableError {
    /// Returns the member with the fault, if the value is an object and the fault is in one of its members.
    pub(super) fn member(&self) -> Option<&str> {
        self.member.as_deref()
    }

    /// Turns this into the error of the value around it, which has the faulty one at `step`: a name, or an index in
    /// brackets.
    fn below(self, step: &str, member: Option<String>) -> UnreadableError {
        let dot = if self.path.is_empty() || self.path.starts_with('[') { "" } else { "." };
        UnreadableError {
            path: format!("{step}{dot}{}", self.path),
            member,
            fault: self.fault,
        }
    }
}

/// Returns the kind of a value, without the value.
const fn kind(found: &Unexpected<'_>) -> &'static str {
    match found {
        Unexpected::Bool(_) => "a boolean",
        Unexpected::Unsigned(_) | Unexpected::Signed(_) | Unexpected::Float(_) => "a number",
        Unexpected::Char(_) | Unexpected::Str(_) => "a text",
        Unexpected::Bytes(_) => "bytes",
        Unexpected::Unit | Unexpected::Option => "null",
        Unexpected::NewtypeStruct | Unexpected::Other(_) => "another value",
        Unexpected::Seq => "an array",
        Unexpected::Map => "an object",
        Unexpected::Enum | Unexpected::UnitVariant | Unexpected::NewtypeVariant | Unexpected::TupleVariant | Unexpected::StructVariant => "a variant",
    }
}

impl Error for UnreadableError {
    fn custom<T: Display>(message: T) -> UnreadableError {
        UnreadableError {
            path: String::new(),
            member: None,
            fault: message.to_string(),
        }
    }

    fn invalid_type(found: Unexpected<'_>, expected: &dyn Expected) -> UnreadableError {
        UnreadableError::custom(format_args!("{} stands in the place of {expected}", kind(&found)))
    }

    fn invalid_value(found: Unexpected<'_>, expected: &dyn Expected) -> UnreadableError {
        UnreadableError::custom(format_args!("{} is not {expected}", kind(&found)))
    }
}

// There's no derive for this: only the message is kept.
impl From<JsonError> for UnreadableError {
    fn from(error: JsonError) -> UnreadableError {
        UnreadableError::custom(error)
    }
}

/// The items of an array that haven't been read yet.
struct Items<'j> {
    /// The array.
    array: JsonReader<'j>,
    /// The ones that haven't been read yet, each with its position.
    rest: Enumerate<Iter<'j, Json>>,
}

impl<'de> SeqAccess<'de> for Items<'de> {
    type Error = UnreadableError;

    fn next_element_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, UnreadableError> {
        let next = self.rest.next();
        let read = next.map(|(index, item)| {
            seed.deserialize(self.array.part(item))
                .map_err(|error| error.below(&format!("[{index}]"), None))
        });
        read.transpose()
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.rest.len())
    }
}

/// The members of an object that haven't been read yet.
struct Members<'j> {
    /// The object.
    object: JsonReader<'j>,
    /// The ones whose name hasn't been read yet.
    rest: ObjectIter<'j>,
    /// The one whose value comes next.
    current: Option<(&'j str, &'j Json)>,
}

impl<'de> MapAccess<'de> for Members<'de> {
    type Error = UnreadableError;

    fn next_key_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<Option<S::Value>, UnreadableError> {
        self.current = self.rest.next();
        self.current.map(|(name, _)| seed.deserialize(name.into_deserializer())).transpose()
    }

    fn next_value_seed<S: DeserializeSeed<'de>>(&mut self, seed: S) -> Result<S::Value, UnreadableError> {
        let Some((name, value)) = self.current.take() else {
            return Err(UnreadableError::custom("a value has no name"));
        };
        let read = seed.deserialize(self.object.part(value));
        read.map_err(|error| error.below(name, Some(name.to_owned())))
    }

    fn size_hint(&self) -> Option<usize> {
        Some(self.rest.len())
    }
}

/// Reads all the `items` of `array`.
fn read_items<'de, V: Visitor<'de>>(array: JsonReader<'de>, items: &'de [Json], visitor: V) -> Result<V::Value, UnreadableError> {
    let mut unread = Items {
        array,
        rest: items.iter().enumerate(),
    };
    let read = visitor.visit_seq(&mut unread)?;
    if unread.rest.len() == 0 {
        Ok(read)
    } else {
        Err(Error::invalid_length(items.len(), &"fewer items"))
    }
}

/// Hands a number to the JSON library's deserializer when it's asked for as a primitive.
macro_rules! read_primitive {
    ($($method:ident)*) => {
        $(
            fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, UnreadableError> {
                match self.json {
                    Json::Number(_) => Ok(jstrict::Deserializer::new(self.json).$method(visitor)?),
                    Json::Null | Json::Bool(_) | Json::String(_) | Json::Array(_) | Json::Object(_) => self.deserialize_any(visitor),
                }
            }
        )*
    };
}

impl<'de> Deserializer<'de> for JsonReader<'de> {
    type Error = UnreadableError;

    read_primitive! {
        deserialize_i8 deserialize_i16 deserialize_i32 deserialize_i64 deserialize_i128
        deserialize_u8 deserialize_u16 deserialize_u32 deserialize_u64 deserialize_u128
        deserialize_f32 deserialize_f64
    }

    forward_to_deserialize_any! {
        bool char str string bytes byte_buf unit unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, UnreadableError> {
        match self.json {
            Json::Array(items) => read_items(self, items, visitor),
            Json::Object(members) => visitor.visit_map(self.members(members)),
            Json::Number(number) => self.read_number(number, visitor),
            Json::Null => visitor.visit_unit(),
            Json::Bool(value) => visitor.visit_bool(*value),
            Json::String(text) => visitor.visit_str(text),
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, UnreadableError> {
        if self.json.is_null() {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _: &'static str, visitor: V) -> Result<V::Value, UnreadableError> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(self, _: &'static str, _: &'static [&'static str], visitor: V) -> Result<V::Value, UnreadableError> {
        match self.json {
            Json::String(name) => visitor.visit_enum(name.as_str().into_deserializer()),
            Json::Object(members) if members.len() == 1 => visitor.visit_enum(MapAccessDeserializer::new(self.members(members))),
            Json::Object(_) => Err(UnreadableError::custom("an object in the place of a variant has one member")),
            Json::Null | Json::Bool(_) | Json::Number(_) | Json::Array(_) => self.deserialize_any(visitor),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{OtherFields, RawJson, ShapeError};
    use serde::{Deserialize, de::DeserializeOwned};
    use std::f64::consts::PI;

    /// A document with fields of every kind the crate reads.
    #[derive(Debug, Deserialize)]
    struct Document {
        size: Option<u64>,
        ratio: f64,
        kind: Kind,
        data: RawJson,
        parts: Vec<Document>,
        #[serde(flatten)]
        other: OtherFields,
    }

    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(rename_all = "lowercase")]
    enum Kind {
        Table,
        View,
    }

    fn read<T: DeserializeOwned>(text: &str) -> Result<T, ShapeError> {
        text.parse::<RawJson>().unwrap().read_exactly()
    }

    #[test]
    fn every_number_a_field_takes_as_json_is_kept_as_it_was_received() {
        let numbers = "[12345678901234567890123,-9007199254740993,3.14159265358979323846264338,1.50,1e3,1e400,-7,0]";
        let text = format!(
            r#"{{"size": 7, "ratio": 0.5, "kind": "table", "data": {numbers}, "numbers": {numbers},
                "parts": [{{"size": null, "ratio": 2, "kind": "view", "data": null, "parts": [], "nested": {{"n": {numbers}}}}}]}}"#
        );
        let document: Document = read(&text).unwrap();
        assert_eq!((document.size, document.ratio, document.kind), (Some(7), 0.5, Kind::Table));
        assert_eq!(document.data.to_string(), numbers);
        assert_eq!(document.other.to_string(), format!(r#"{{"numbers":{numbers}}}"#));
        let part = &document.parts[0];
        assert_eq!((part.size, part.ratio, &part.kind), (None, 2.0, &Kind::View));
        assert_eq!(part.other.to_string(), format!(r#"{{"nested":{{"n":{numbers}}}}}"#));
    }

    #[test]
    fn a_field_of_a_caller_that_takes_any_json_gets_a_long_number_rounded() {
        let json: RawJson = r#"{"n":[21.6666666666666667,123456789012345678901,1e20,1e400,1.5,-7]}"#.parse().unwrap();
        let rounded = r#"{"n":[21.666666666666668,1.2345678901234568e+20,1e+20,null,1.5,-7]}"#;
        assert_eq!(json.clone().read::<serde_json::Value>().unwrap().to_string(), rounded);
        assert_eq!(json.read::<RawJson>().unwrap(), rounded.parse().unwrap());
    }

    #[test]
    fn a_field_of_a_caller_that_is_a_number_gets_every_digit() {
        /// The places where a caller can have a number.
        #[derive(Debug, PartialEq, Deserialize)]
        enum Count {
            Whole(u128),
            Range { from: i128, to: Option<f64> },
            None,
        }
        let json: RawJson = r#"[{"Whole":123456789012345678901},{"Range":{"from":-123456789012345678901,"to":0.1}},"None"]"#
            .parse()
            .unwrap();
        let range = Count::Range {
            from: -123_456_789_012_345_678_901,
            to: Some(0.1),
        };
        assert_eq!(
            json.read::<Vec<Count>>().unwrap(),
            [Count::Whole(123_456_789_012_345_678_901), range, Count::None]
        );
    }

    #[test]
    fn a_variant_of_another_shape_is_refused() {
        assert_eq!(read::<Kind>("7").unwrap_err().to_string(), "a number stands in the place of enum Kind");
        assert_eq!(
            read::<Vec<Kind>>(r#"[{"table":null,"view":null}]"#).unwrap_err().to_string(),
            "[0]: an object in the place of a variant has one member"
        );
        assert!(read::<Kind>(r#""chart""#).is_err());
    }

    #[test]
    fn a_long_number_is_rounded_only_for_a_field_that_is_a_float() {
        assert_eq!(read::<f64>("3.14159265358979323846264338").unwrap(), PI);
        assert!(read::<u64>("1.5").is_err());
    }

    #[test]
    fn an_error_does_not_show_the_value_that_stands_in_the_wrong_place() {
        for text in [
            r#""hunter2""#,
            r#"["hunter2"]"#,
            r#"{"size": "hunter2"}"#,
            r#"{"size": 1, "ratio": 1, "kind": "view", "data": 1, "parts": "hunter2"}"#,
            r#"{"size": 1, "ratio": 1, "kind": "view", "data": 1, "parts": ["hunter2"]}"#,
        ] {
            let error = read::<Document>(text).unwrap_err();
            assert!(!format!("{error} {error:?}").contains("hunter2"), "{error}");
        }
        assert_eq!(
            read::<Vec<u8>>(r#""hunter2""#).unwrap_err().to_string(),
            "a text stands in the place of a sequence"
        );
        assert_eq!(read::<u8>("-7").unwrap_err().to_string(), "expected u8, found -7");
    }

    #[test]
    fn an_error_says_where_the_value_is() {
        let part = r#"{"ratio": 1, "kind": "view", "data": 1, "parts": []}"#;
        let nested = format!(r#"{{"ratio": 1, "kind": "view", "data": 1, "parts": [{part}, {{"size": "7"}}]}}"#);
        assert_eq!(
            read::<Document>(&nested).unwrap_err().to_string(),
            "parts[1].size: a text stands in the place of u64"
        );
        assert_eq!(
            read::<Vec<Vec<u8>>>("[[1], [1, null]]").unwrap_err().to_string(),
            "[1][1]: null stands in the place of u8"
        );
    }

    #[test]
    fn a_value_of_another_shape_is_refused() {
        assert!(read::<Document>(r#"{"size": "large"}"#).is_err());
        assert!(read::<(u8, u8)>("[1, 2, 3]").is_err());
        assert_eq!(read::<(u8, u8)>("[1, 2]").unwrap(), (1, 2));
    }
}
