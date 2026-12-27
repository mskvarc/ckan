//! Writes the crate's types as JSON, with every number as it was received.

use crate::model::json_reader::NUMBER;
use jstrict::{Error as JsonError, NumberBuf, Object, Str, Value as Json};
use serde::{
    Serialize,
    Serializer,
    ser::{Error, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple, SerializeTupleStruct, SerializeTupleVariant},
};
use std::{
    error::Error as StdError,
    fmt::{Debug, Display},
};

/// Writes a value as JSON. Everything the crate sends goes through it.
///
/// It differs from the JSON library's serializer in three ways:
///
/// - A number that's too long for any of Rust's number types is kept as it was received. [`keeps_long_numbers`] tells
///   this serializer from the ones that can't do that.
/// - A member has one value. When two members have the same name, the JSON library writes both, and the site takes the
///   second. That way the id of a call and the id in the document it sends would become one, and the call would change
///   another record. `null` doesn't count as a value, so a member that has a value replaces it.
/// - NaN and infinity become `null`, as they do in [`RawJson`](crate::model::RawJson). For the JSON library they're an
///   error.
struct ExactWriter;

/// Why a value can't be written as JSON.
#[derive(Debug, thiserror::Error)]
pub(super) enum Unwritten {
    /// The JSON library can't write it.
    #[error(transparent)]
    Json(#[from] JsonError),
    /// A member has two values.
    #[error("the field `{name}` has two values")]
    Repeated {
        /// The member's name.
        name: String,
    },
}

/// The error of [`ExactWriter`], which lets a value know what's writing it.
#[derive(Debug, derive_more::Display)]
struct WriteError(Unwritten);

/// The source of a [`WriteError`], which no other serializer's error has.
#[derive(Debug, thiserror::Error)]
#[error("it is written by the crate")]
struct ByTheCrate;

// There's no derive for this: `thiserror` would make the inner error the source.
impl<E: Into<Unwritten>> From<E> for WriteError {
    fn from(error: E) -> WriteError {
        WriteError(error.into())
    }
}

// There's no derive for this: the source is a marker, not a cause.
impl StdError for WriteError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&ByTheCrate)
    }
}

impl Error for WriteError {
    fn custom<T: Display>(message: T) -> WriteError {
        JsonError::custom(message).into()
    }
}

/// Writes a value as JSON, with every number as it is.
pub(super) fn write<T: Serialize + ?Sized>(value: &T) -> Result<Json, Unwritten> {
    value.serialize(ExactWriter).map_err(|WriteError(unwritten)| unwritten)
}

/// Returns whether `S` writes for the crate, and so takes numbers of any length.
///
/// Any other serializer has only Rust's number types. `serde` has no way to ask a serializer what it is, but you can
/// make its error from a message and look at that.
pub(super) fn keeps_long_numbers<S: Serializer>() -> bool {
    S::Error::custom("").source().is_some_and(<dyn StdError>::is::<ByTheCrate>)
}

/// What the written members form.
enum Shape {
    /// An object with these members.
    Object,
    /// An object whose one member is named after an enum variant and has these members in it.
    Variant(&'static str),
    /// A number, whose text is the only member.
    Number,
}

/// The members written so far.
struct Members {
    /// The members.
    written: Object,
    /// The name of the member whose value comes next.
    name: Option<Str>,
    /// What they form.
    shape: Shape,
}

/// The items written so far.
struct Items {
    /// The items.
    written: Vec<Json>,
    /// The name of an enum variant, which is written as the only member of an object, with the items in it.
    variant: Option<&'static str>,
}

/// An object with one member.
fn alone(name: &'static str, value: Json) -> Json {
    Json::Object(Object::from([(name, value)]))
}

impl Members {
    /// Starts without members, for a value of this `shape`.
    const fn none(shape: Shape) -> Members {
        Members {
            written: Object::new(),
            name: None,
            shape,
        }
    }

    /// Writes one member. If it's already there with the same value, it isn't written again.
    fn write<T: Serialize + ?Sized>(&mut self, name: Str, value: &T) -> Result<(), WriteError> {
        let value = value.serialize(ExactWriter)?;
        match self.written.get_last_mut(&name) {
            None => self.written.push(name, value),
            Some(written) if *written == value || value.is_null() => {}
            Some(written) if written.is_null() => *written = value,
            Some(_) => return Err(Unwritten::Repeated { name: name.into() }.into()),
        }
        Ok(())
    }

    /// What was written.
    fn finish(self) -> Result<Json, WriteError> {
        match self.shape {
            Shape::Object => Ok(Json::Object(self.written)),
            Shape::Variant(name) => Ok(alone(name, Json::Object(self.written))),
            Shape::Number => {
                let text = self.written.get_last(NUMBER).and_then(Json::as_str).unwrap_or_default();
                Ok(Json::Number(text.parse::<NumberBuf>().map_err(WriteError::custom)?))
            }
        }
    }
}

impl Items {
    /// Starts without items, for the enum variant `variant` if there is one.
    const fn none(variant: Option<&'static str>) -> Items {
        Items { written: Vec::new(), variant }
    }

    /// Writes one item.
    fn write<T: Serialize + ?Sized>(&mut self, item: &T) -> Result<(), WriteError> {
        self.written.push(item.serialize(ExactWriter)?);
        Ok(())
    }

    /// What was written.
    fn finish(self) -> Json {
        let items = Json::Array(self.written.into());
        match self.variant {
            Some(name) => alone(name, items),
            None => items,
        }
    }
}

/// Leaves values without parts to the JSON library.
macro_rules! write_as_the_library {
    ($($method:ident($($argument:ident: $type:ty),*);)*) => {
        $(
            fn $method(self $(, $argument: $type)*) -> Result<Json, WriteError> {
                Ok(jstrict::Serializer::new().$method($($argument),*)?)
            }
        )*
    };
}

impl Serializer for ExactWriter {
    type Error = WriteError;
    type Ok = Json;
    type SerializeMap = Members;
    type SerializeSeq = Items;
    type SerializeStruct = Members;
    type SerializeStructVariant = Members;
    type SerializeTuple = Items;
    type SerializeTupleStruct = Items;
    type SerializeTupleVariant = Items;

    write_as_the_library! {
        serialize_bool(value: bool);
        serialize_i8(value: i8);
        serialize_i16(value: i16);
        serialize_i32(value: i32);
        serialize_i64(value: i64);
        serialize_i128(value: i128);
        serialize_u8(value: u8);
        serialize_u16(value: u16);
        serialize_u32(value: u32);
        serialize_u64(value: u64);
        serialize_u128(value: u128);
        serialize_char(value: char);
        serialize_str(value: &str);
        serialize_bytes(value: &[u8]);
        serialize_none();
        serialize_unit();
        serialize_unit_struct(name: &'static str);
        serialize_unit_variant(name: &'static str, index: u32, variant: &'static str);
    }

    fn serialize_f32(self, value: f32) -> Result<Json, WriteError> {
        Ok(Json::try_from(value).unwrap_or_default())
    }

    fn serialize_f64(self, value: f64) -> Result<Json, WriteError> {
        Ok(Json::try_from(value).unwrap_or_default())
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Json, WriteError> {
        value.serialize(self)
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, _: &'static str, value: &T) -> Result<Json, WriteError> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(self, _: &'static str, _: u32, variant: &'static str, value: &T) -> Result<Json, WriteError> {
        Ok(alone(variant, value.serialize(self)?))
    }

    fn serialize_seq(self, _: Option<usize>) -> Result<Items, WriteError> {
        Ok(Items::none(None))
    }

    fn serialize_tuple(self, _: usize) -> Result<Items, WriteError> {
        Ok(Items::none(None))
    }

    fn serialize_tuple_struct(self, _: &'static str, _: usize) -> Result<Items, WriteError> {
        Ok(Items::none(None))
    }

    fn serialize_tuple_variant(self, _: &'static str, _: u32, variant: &'static str, _: usize) -> Result<Items, WriteError> {
        Ok(Items::none(Some(variant)))
    }

    fn serialize_map(self, _: Option<usize>) -> Result<Members, WriteError> {
        Ok(Members::none(Shape::Object))
    }

    fn serialize_struct(self, name: &'static str, _: usize) -> Result<Members, WriteError> {
        Ok(Members::none(if name == NUMBER { Shape::Number } else { Shape::Object }))
    }

    fn serialize_struct_variant(self, _: &'static str, _: u32, variant: &'static str, _: usize) -> Result<Members, WriteError> {
        Ok(Members::none(Shape::Variant(variant)))
    }
}

/// Writes the items of anything that's a list. `serde` has a separate trait for each kind of list.
macro_rules! write_items {
    ($($kind:ident::$method:ident;)*) => {
        $(
            impl $kind for Items {
                type Error = WriteError;
                type Ok = Json;

                fn $method<T: Serialize + ?Sized>(&mut self, item: &T) -> Result<(), WriteError> {
                    self.write(item)
                }

                fn end(self) -> Result<Json, WriteError> {
                    Ok(self.finish())
                }
            }
        )*
    };
}

write_items! {
    SerializeSeq::serialize_element;
    SerializeTuple::serialize_element;
    SerializeTupleStruct::serialize_field;
    SerializeTupleVariant::serialize_field;
}

/// Writes the fields of a struct. `serde` has two kinds of struct.
macro_rules! write_fields {
    ($($kind:ident;)*) => {
        $(
            impl $kind for Members {
                type Error = WriteError;
                type Ok = Json;

                fn serialize_field<T: Serialize + ?Sized>(&mut self, name: &'static str, value: &T) -> Result<(), WriteError> {
                    self.write(name.into(), value)
                }

                fn end(self) -> Result<Json, WriteError> {
                    self.finish()
                }
            }
        )*
    };
}

write_fields! {
    SerializeStruct;
    SerializeStructVariant;
}

impl SerializeMap for Members {
    type Error = WriteError;
    type Ok = Json;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), WriteError> {
        // The JSON library only writes a key as part of an object, so we make one and take the key out of it.
        let keyed = jstrict::Serializer::new().collect_map([(key, ())])?;
        self.name = Object::try_from(keyed).map_err(WriteError::custom)?.into_iter().next().map(|(name, _)| name);
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), WriteError> {
        let name = self.name.take().ok_or_else(|| WriteError::custom("a value has no name"))?;
        self.write(name, value)
    }

    fn end(self) -> Result<Json, WriteError> {
        self.finish()
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{FieldsError, OtherFields, RawJson};
    use serde::Serialize;
    use std::collections::BTreeMap;

    /// A document with plugin fields.
    #[derive(Serialize)]
    struct Titled {
        title: Option<&'static str>,
        #[serde(flatten)]
        other: OtherFields,
    }

    /// The JSON a value is written as.
    fn written<T: Serialize>(value: T) -> String {
        RawJson::try_new(&value).unwrap().to_string()
    }

    #[test]
    fn a_value_of_every_shape_is_written_as_any_json_library_writes_it() {
        /// The ways an enum can be written.
        #[derive(Serialize)]
        #[serde(rename_all = "lowercase")]
        enum Key {
            None,
            Id(u8),
            Pair(u8, char),
            Both { id: u8, name: &'static str },
        }
        #[derive(Serialize)]
        struct Unit;
        #[derive(Serialize)]
        struct Pair(f32, f64);
        let keys = [Key::None, Key::Id(7), Key::Pair(7, 'a'), Key::Both { id: 7, name: "a" }];
        let value = (
            keys,
            Unit,
            Pair(0.1, 0.25),
            Some(-1_i8),
            None::<u8>,
            (true, "b"),
            BTreeMap::from([(2, "b"), (1, "a")]),
        );
        assert_eq!(written(&value), serde_json::to_string(&value).unwrap());
    }

    #[test]
    fn a_number_of_any_length_is_written_as_it_is() {
        let numbers = "[21.6666666666666667,1e400,-123456789012345678901234567890123456789012345678901234567890,1.5]";
        let list: Vec<RawJson> = numbers.parse::<RawJson>().unwrap().read_exactly().unwrap();
        assert_eq!(written(&list), numbers);
        let other = OtherFields::default().with("n", numbers.parse::<RawJson>().unwrap());
        assert!(written(Titled { title: None, other }).contains("21.6666666666666667"));
    }

    #[test]
    fn a_member_with_two_values_is_refused_at_any_depth() {
        let titled = |title: &str| Titled {
            title: Some("a"),
            other: OtherFields::default().with("notes", "b").with("title", title),
        };
        assert!(matches!(OtherFields::try_new(&titled("c")), Err(FieldsError::Repeated { name }) if name == "title"));
        assert_eq!(OtherFields::try_new(&titled("a")).unwrap().to_string(), r#"{"title":"a","notes":"b"}"#);
        let error = RawJson::try_new(&[titled("c")]).unwrap_err();
        assert_eq!(error.to_string(), "the field `title` has two values");
    }

    #[test]
    fn a_member_without_a_value_gives_way_to_one_with_a_value() {
        let other = |title: RawJson| OtherFields::default().with("title", title);
        let (null, text) = ("null".parse::<RawJson>().unwrap(), RawJson::from("b"));
        assert_eq!(
            written(Titled {
                title: None,
                other: other(text)
            }),
            r#"{"title":"b"}"#
        );
        assert_eq!(
            written(Titled {
                title: Some("a"),
                other: other(null)
            }),
            r#"{"title":"a"}"#
        );
    }

    #[test]
    fn what_is_not_a_number_is_written_as_null() {
        assert_eq!(written([Some(1.5), Some(f64::NAN), Some(f64::INFINITY), None]), "[1.5,null,null,null]");
        assert_eq!(written([f32::NAN]), "[null]");
    }

    #[test]
    fn a_value_that_json_cannot_have_is_refused() {
        assert!(RawJson::try_new(&BTreeMap::from([(vec![1], "a")])).is_err());
    }
}
