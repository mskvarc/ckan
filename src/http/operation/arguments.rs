//! The arguments of a call.

use crate::{
    http::{Upload, operation::ArgumentName},
    model::{FieldsError, OtherFields, RawJson},
};
use serde::Serialize;
use std::{
    collections::HashSet,
    fmt::{self, Debug, Formatter},
};

/// A call's arguments by name, as they're sent, and the files it uploads.
///
/// If an operation's fields are named like the arguments of its action, it derives `Serialize` and turns itself into
/// them. `Debug` shows only their names, since an argument can be a password.
///
/// ```
/// use ckan::http::operation::Arguments;
/// use serde::Serialize;
///
/// #[derive(Serialize)]
/// struct HarvestSourceList {
///     #[serde(skip_serializing_if = "Option::is_none")]
///     only_mine: Option<bool>,
/// }
///
/// let arguments = Arguments::try_new(&HarvestSourceList {
///     only_mine: Some(true),
/// })?;
/// assert_eq!(format!("{arguments:?}"), r#"Arguments(["only_mine"])"#);
/// assert_eq!(
///     Arguments::try_new(&HarvestSourceList { only_mine: None })?,
///     Arguments::none()
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Arguments {
    /// The arguments that are JSON.
    members: OtherFields,
    /// The arguments that are files.
    files: Vec<(ArgumentName, Upload)>,
}

/// Why a value can't be the arguments of a call.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ArgumentsError {
    /// The value isn't written as a JSON object, or an argument has two values. That happens to `id` when a call names
    /// one record and sends a document with the id of another, and to any argument that gets two files.
    #[error("the arguments of a call are the members of a JSON object, each with one value")]
    Members(#[from] FieldsError),
}

impl Arguments {
    /// No arguments.
    #[must_use]
    pub fn none() -> Arguments {
        Arguments::default()
    }

    /// Writes `arguments` as a JSON object and takes each member as the argument of that name.
    ///
    /// # Errors
    ///
    /// Returns [`ArgumentsError`] when the value isn't written as a JSON object, or has a member with two values.
    pub fn try_new<T: Serialize + ?Sized>(arguments: &T) -> Result<Arguments, ArgumentsError> {
        Ok(Arguments {
            members: OtherFields::try_new(arguments)?,
            files: Vec::new(),
        })
    }

    /// Adds the file for the argument `name`. It can be `None` when the argument isn't set.
    ///
    /// ```
    /// use ckan::http::{Upload, operation::Arguments};
    ///
    /// let logo = Upload::new("logo.png", vec![0x89, 0x50]);
    /// let arguments = Arguments::none().with_file("image_upload", logo);
    /// assert_eq!(format!("{arguments:?}"), r#"Arguments(["image_upload"])"#);
    /// ```
    #[must_use]
    pub fn with_file(mut self, name: impl Into<ArgumentName>, file: impl Into<Option<Upload>>) -> Arguments {
        self.files.extend(file.into().map(|file| (name.into(), file)));
        self
    }

    /// Adds `value` for the argument `name`. It can be `None` when the argument isn't set.
    pub(crate) fn with(self, name: &str, value: Option<RawJson>) -> Arguments {
        match value {
            Some(value) => Arguments {
                members: self.members.with(name, value),
                ..self
            },
            None => self,
        }
    }

    /// Checks that each file is the only value of its argument, including the file that's sent piece by piece as
    /// `streamed`. Otherwise CKAN silently takes the first of two files, and a file over any other value.
    pub(crate) fn check_files(&self, streamed: Option<&ArgumentName>) -> Result<(), ArgumentsError> {
        let mut taken: HashSet<&str> = self.members.names().collect();
        let mut files = self.files.iter().map(|(name, _)| name).chain(streamed);
        match files.find(|name| !taken.insert(name.as_str())) {
            Some(name) => Err(FieldsError::Repeated { name: name.to_string() }.into()),
            None => Ok(()),
        }
    }

    /// The arguments that aren't files, as the JSON object that's sent.
    pub(crate) fn json(&self) -> String {
        self.members.to_string()
    }

    /// The files, each with the argument it's for.
    pub(crate) fn files(&self) -> &[(ArgumentName, Upload)] {
        &self.files
    }
}

// No derive can show the names of the members without their values.
impl Debug for Arguments {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let names: Vec<&str> = self.members.names().chain(self.files.iter().map(|(name, _)| name.as_str())).collect();
        formatter.debug_tuple("Arguments").field(&names).finish()
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        http::{
            SiteProfile,
            operation::{Arguments, ArgumentsError, Operation, ResourceUpdate},
        },
        model::{FieldsError, OtherFields, RawJson, ResourceDraft},
    };
    use std::collections::BTreeMap;

    #[test]
    fn the_unknown_fields_of_a_document_are_sent_in_order_and_with_every_digit() {
        let text = r#"{"zeta":[12345678901234567890123,3.14159265358979323846264338,1e400],"alpha":{"b":null,"a":"x"}}"#;
        let fields: OtherFields = text.parse::<RawJson>().unwrap().read_exactly().unwrap();
        assert_eq!(Arguments::try_new(&fields).unwrap().json(), text);
    }

    #[test]
    fn a_call_cannot_change_one_record_and_send_the_id_of_another() {
        let draft = ResourceDraft::builder().id("c3d4").build();
        let arguments = |id: &str| ResourceUpdate::builder(id, &draft).build().arguments(&SiteProfile::unknown());
        assert_eq!(arguments("c3d4").unwrap().json(), r#"{"id":"c3d4"}"#);
        let refused = arguments("a1b2");
        assert!(matches!(refused, Err(ArgumentsError::Members(FieldsError::Repeated { name })) if name == "id"));
    }

    #[test]
    fn the_value_of_an_argument_is_not_shown() {
        let arguments = Arguments::try_new(&BTreeMap::from([("name", "dana"), ("password", "correct horse")])).unwrap();
        assert_eq!(format!("{arguments:?}"), r#"Arguments(["name", "password"])"#);
    }
}
