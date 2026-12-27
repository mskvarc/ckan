//! Reads JSON of any shape, from any library.

use crate::model::{RawJson, json_reader::NUMBER};
use jstrict::{NumberBuf, Object, Str, Value as Json};
use serde::{
    Deserializer,
    de::{Error, MapAccess, SeqAccess, Visitor},
};
use std::fmt::{self, Formatter};

/// Reads any JSON.
///
/// The JSON library can do this too, but it refuses a decimal that another library has read, because that library may
/// have rounded it. You can read the crate's types with any library though, such as `serde_json`, and a plugin field can
/// well be a decimal. So we take a decimal the way we get it.
pub(super) fn read_value<'de, D: Deserializer<'de>>(json: D) -> Result<Json, D::Error> {
    json.deserialize_any(AnyValue)
}

/// Reads an object with any members. It's never taken for a number, whatever its members are called.
pub(super) fn read_object<'de, D: Deserializer<'de>>(json: D) -> Result<Object, D::Error> {
    json.deserialize_map(AnyObject)
}

/// Takes any JSON.
struct AnyValue;

/// Takes an object.
struct AnyObject;

/// Takes the types that the JSON library can turn into a value.
macro_rules! take_plain {
    ($($method:ident($plain:ty);)*) => {
        $(
            fn $method<E: Error>(self, value: $plain) -> Result<Json, E> {
                Ok(value.into())
            }
        )*
    };
}

/// Reads the remaining members and adds them to `object`.
fn read_rest<'de, A: MapAccess<'de>>(mut object: Object, mut members: A) -> Result<Object, A::Error> {
    while let Some((name, value)) = members.next_entry::<Str, RawJson>()? {
        object.push(name, value.into_json());
    }
    Ok(object)
}

impl<'de> Visitor<'de> for AnyValue {
    type Value = Json;

    take_plain! {
        visit_bool(bool);
        visit_i64(i64);
        visit_u64(u64);
        visit_str(&str);
        visit_string(String);
    }

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("any JSON value")
    }

    /// JSON has no number for infinity or NaN. They become `null`, as with any JSON library.
    fn visit_f64<E: Error>(self, value: f64) -> Result<Json, E> {
        Ok(Json::try_from(value).unwrap_or_default())
    }

    fn visit_none<E: Error>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_unit<E: Error>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, json: D) -> Result<Json, D::Error> {
        read_value(json)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Json, A::Error> {
        let mut read = Vec::new();
        while let Some(item) = items.next_element::<RawJson>()? {
            read.push(item.into_json());
        }
        Ok(read.into())
    }

    /// Reads an object, or a number that arrives as the text of a member named [`NUMBER`].
    fn visit_map<A: MapAccess<'de>>(self, mut members: A) -> Result<Json, A::Error> {
        let mut object = Object::new();
        match members.next_key::<Str>()? {
            None => return Ok(Json::Object(object)),
            Some(name) if name == NUMBER => {
                let number: Result<NumberBuf, _> = members.next_value::<String>()?.parse();
                return number.map(Json::Number).map_err(A::Error::custom);
            }
            Some(name) => object.push(name, members.next_value::<RawJson>()?.into_json()),
        }
        read_rest(object, members).map(Json::Object)
    }
}

impl<'de> Visitor<'de> for AnyObject {
    type Value = Object;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, members: A) -> Result<Object, A::Error> {
        read_rest(Object::new(), members)
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{OtherFields, RawJson};
    use serde::Deserialize;

    /// A document with plugin fields.
    #[derive(Deserialize)]
    struct Titled {
        title: String,
        #[serde(flatten)]
        other: OtherFields,
    }

    #[test]
    fn another_library_reads_json_of_any_shape() {
        let text = r#"{"a":[1.5,-7,18446744073709551615,0.1],"b":{"c":null,"d":true,"e":"x"},"f":[],"g":{}}"#;
        assert_eq!(serde_json::from_str::<RawJson>(text).unwrap().to_string(), text);
    }

    #[test]
    fn another_library_reads_a_decimal_among_the_fields_of_a_plugin() {
        let titled: Titled = serde_json::from_str(r#"{"title":"Air","mean":21.5,"range":[0.5,{"max":40.25}]}"#).unwrap();
        assert_eq!(titled.title, "Air");
        assert_eq!(titled.other.to_string(), r#"{"mean":21.5,"range":[0.5,{"max":40.25}]}"#);
    }

    #[test]
    fn a_member_that_is_there_twice_is_kept_twice() {
        let text = r#"{"a":1,"a":2}"#;
        assert_eq!(serde_json::from_str::<RawJson>(text).unwrap().to_string(), text);
        assert_eq!(serde_json::from_str::<OtherFields>(text).unwrap().to_string(), text);
    }
}
