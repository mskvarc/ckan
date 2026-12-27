//! The fields of a document that the crate doesn't know.

use crate::model::{
    RawJson,
    ShapeError,
    UnwritableError,
    any_json::read_object,
    exact_writer::{Unwritten, write},
    raw_json::write_members,
};
use jstrict::{Object, Value as Json};
use serde::{Deserialize, Serialize, Serializer, de::DeserializeOwned};

/// The fields of a document that the crate has no member for, in document order.
///
/// Plugins add fields to almost everything CKAN returns. They're kept here, and [`read`](Self::read) turns them into a
/// type of your own. To send such fields, make them from a type of your own with [`try_new`](Self::try_new), or one by
/// one with [`with`](Self::with).
///
/// ```
/// use ckan::model::SiteStatus;
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct Maintenance {
///     read_only: bool,
/// }
///
/// let status: SiteStatus = serde_json::from_str(
///     r#"{"site_title": "Open data", "site_description": "", "site_url": "https://data.example.org",
///         "locale_default": "en", "extensions": [], "read_only": true}"#,
/// )?;
/// let maintenance: Maintenance = status.other.read()?;
/// assert!(maintenance.read_only);
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, derive_more::Display, Deserialize)]
#[serde(transparent)]
pub struct OtherFields(#[serde(deserialize_with = "read_object")] Object);

/// Why a value can't be the fields of a document.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum FieldsError {
    /// The value isn't written as a JSON object, which is what gives each field its name.
    #[error("the fields of a document are an object, with a member for each field")]
    NotAnObject,
    /// The value can't be written as JSON.
    #[error("a field cannot be written as JSON")]
    Unwritable(#[from] UnwritableError),
    /// A field has two values, for example because it's set as a field of the crate and again among a plugin's fields.
    #[error("the field `{name}` has two values")]
    Repeated {
        /// The field's name.
        name: String,
    },
}

// There's no derive for this: a field with two values gets an error of its own.
impl From<Unwritten> for FieldsError {
    fn from(unwritten: Unwritten) -> FieldsError {
        match unwritten {
            Unwritten::Repeated { name } => FieldsError::Repeated { name },
            json @ Unwritten::Json(_) => FieldsError::Unwritable(json.into()),
        }
    }
}

// No derive can write a number for a serializer that has no type for it.
impl Serialize for OtherFields {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        write_members(&self.0, serializer)
    }
}

impl OtherFields {
    /// Makes a field of each member that `fields` is written with, under the same name.
    ///
    /// ```
    /// use ckan::model::OtherFields;
    /// use serde::Serialize;
    ///
    /// #[derive(Serialize)]
    /// struct Coverage {
    ///     spatial_coverage: &'static str,
    /// }
    ///
    /// let fields = OtherFields::try_new(&Coverage {
    ///     spatial_coverage: "north",
    /// })?;
    /// assert_eq!(fields.to_string(), r#"{"spatial_coverage":"north"}"#);
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`FieldsError`] when the value isn't written as a JSON object, or has a member with two values.
    pub fn try_new<T: Serialize + ?Sized>(fields: &T) -> Result<OtherFields, FieldsError> {
        match write(fields)? {
            Json::Object(members) => Ok(OtherFields(members)),
            Json::Null | Json::Bool(_) | Json::Number(_) | Json::String(_) | Json::Array(_) => Err(FieldsError::NotAnObject),
        }
    }

    /// Sets the field `name` to `value`, replacing any value it already has.
    ///
    /// ```
    /// use ckan::model::OtherFields;
    ///
    /// let fields = OtherFields::default()
    ///     .with("frequency", "monthly")
    ///     .with("stations", 12);
    /// assert_eq!(
    ///     fields.to_string(),
    ///     r#"{"frequency":"monthly","stations":12}"#
    /// );
    /// ```
    #[must_use]
    pub fn with(mut self, name: &str, value: impl Into<RawJson>) -> OtherFields {
        self.0.insert(name, value.into().into_json());
        self
    }

    /// Reads the fields into a type of your own, which takes the ones it names and ignores the rest.
    ///
    /// A number too long for its field in `T` is rounded, as with any JSON library.
    ///
    /// # Errors
    ///
    /// Returns [`ShapeError`] when a field is missing or doesn't have the shape `T` expects.
    pub fn read<T: DeserializeOwned>(&self) -> Result<T, ShapeError> {
        // Cloned because the reader needs a whole value, while the document keeps its fields.
        RawJson::from_json(Json::Object(self.0.clone())).read()
    }

    /// Takes the field `name` out if its value is a text.
    pub(super) fn take_text(&mut self, name: &str) -> Option<String> {
        let text = self.0.get_all(name).next()?.as_str()?.to_owned();
        self.0.remove_all(name);
        Some(text)
    }

    /// Returns the names of the fields, in document order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.keys()
    }

    /// Returns the fields one by one, each as a name and its value.
    pub(super) fn into_members(self) -> impl Iterator<Item = (String, RawJson)> {
        self.0.into_iter().map(|(name, value)| (name.into(), RawJson::from_json(value)))
    }

    /// Returns whether the crate has a member for every field of the document.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

// There's no derive for this: the fields become the members of an object.
impl From<OtherFields> for RawJson {
    fn from(fields: OtherFields) -> RawJson {
        RawJson::from_json(Json::Object(fields.0))
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{FieldsError, OtherFields, RawJson};
    use serde::Serialize;
    use std::collections::BTreeMap;

    #[test]
    fn a_value_that_is_an_object_is_taken_member_by_member() {
        /// A value that's written as an object but isn't a struct.
        #[derive(Serialize)]
        #[serde(rename_all = "lowercase")]
        enum Key {
            Id(u8),
        }
        let written = |fields: Result<OtherFields, FieldsError>| fields.unwrap().to_string();
        assert_eq!(written(OtherFields::try_new(&BTreeMap::from([(2, "b"), (1, "a")]))), r#"{"1":"a","2":"b"}"#);
        assert_eq!(written(OtherFields::try_new(&Some(Key::Id(7)))), r#"{"id":7}"#);
    }

    #[test]
    fn a_value_that_is_no_object_is_refused() {
        assert!(matches!(OtherFields::try_new("a"), Err(FieldsError::NotAnObject)));
        assert!(matches!(OtherFields::try_new(&7), Err(FieldsError::NotAnObject)));
        assert!(matches!(OtherFields::try_new(&["a"]), Err(FieldsError::NotAnObject)));
        assert!(matches!(OtherFields::try_new(&()), Err(FieldsError::NotAnObject)));
        let keyed_by_list = BTreeMap::from([(vec![1], "a")]);
        assert!(matches!(OtherFields::try_new(&keyed_by_list), Err(FieldsError::Unwritable(_))));
    }

    #[test]
    fn another_library_writes_a_long_number_as_a_number() {
        let fields: OtherFields = r#"{"mean":21.6666666666666667}"#.parse::<RawJson>().unwrap().read_exactly().unwrap();
        assert_eq!(serde_json::to_string(&fields).unwrap(), r#"{"mean":21.666666666666668}"#);
        assert_eq!(fields.to_string(), r#"{"mean":21.6666666666666667}"#);
    }
}
