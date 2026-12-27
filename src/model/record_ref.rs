//! The id or name of a record, for looking it up.

use crate::model::{DatasetName, GroupName, OrganizationName, RecordId, TagName, UserName, VocabularyName};
use serde::Serialize;

record_ref! {
    /// A dataset, by id or name.
    ///
    /// ```
    /// use ckan::model::{DatasetName, DatasetRef};
    ///
    /// let name: DatasetName = "air-quality-2025".parse()?;
    /// assert_eq!(DatasetRef::from(&name), DatasetRef::from("air-quality-2025"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    DatasetRef, from DatasetName
}

record_ref! {
    /// An organization, by id or name.
    ///
    /// ```
    /// use ckan::model::OrganizationRef;
    ///
    /// let organization = OrganizationRef::from("environment-agency");
    /// assert_eq!(organization.as_str(), "environment-agency");
    /// ```
    OrganizationRef, from OrganizationName
}

record_ref! {
    /// A group, by id or name.
    ///
    /// ```
    /// use ckan::model::GroupRef;
    ///
    /// let group = GroupRef::from("water");
    /// assert_eq!(group.as_str(), "water");
    /// ```
    ///
    /// You can't use the name of an organization here. CKAN would take it, and a call that deletes a group would delete
    /// the organization:
    ///
    /// ```compile_fail,E0277
    /// use ckan::model::{GroupRef, OrganizationName};
    ///
    /// let agency: OrganizationName = "environment-agency".parse().unwrap();
    /// let group = GroupRef::from(agency);
    /// ```
    ///
    /// An id doesn't say what it belongs to, so the id of an organization is taken as it is, and so is plain text.
    GroupRef, from GroupName
}

record_ref! {
    /// A group or an organization, by id or name, for calls that take either.
    ///
    /// ```
    /// use ckan::model::{AnyGroupRef, OrganizationName};
    ///
    /// let agency: OrganizationName = "environment-agency".parse()?;
    /// assert_eq!(AnyGroupRef::from(agency).as_str(), "environment-agency");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    AnyGroupRef, from GroupName, from OrganizationName, from GroupRef, from OrganizationRef
}

record_ref! {
    /// A user, by id or name.
    ///
    /// ```
    /// use ckan::model::UserRef;
    ///
    /// let user = UserRef::from("ada");
    /// assert_eq!(user.as_str(), "ada");
    /// ```
    UserRef, from UserName
}

record_ref! {
    /// A tag, by id or name.
    ///
    /// Tags in different vocabularies can have the same name. A name on its own means a free tag, which belongs to no
    /// vocabulary. An id needs no vocabulary next to it.
    ///
    /// ```
    /// use ckan::model::TagRef;
    ///
    /// let tag = TagRef::from("water quality");
    /// assert_eq!(tag.as_str(), "water quality");
    /// ```
    TagRef, from TagName
}

record_ref! {
    /// A vocabulary, by id or name.
    ///
    /// ```
    /// use ckan::model::VocabularyRef;
    ///
    /// let vocabulary = VocabularyRef::from("genres");
    /// assert_eq!(vocabulary.as_str(), "genres");
    /// ```
    VocabularyRef, from VocabularyName
}

record_ref! {
    /// A record of any kind, by id or name.
    ///
    /// ```
    /// use ckan::model::RecordRef;
    ///
    /// let record = RecordRef::from("air-quality-2025");
    /// assert_eq!(record.as_str(), "air-quality-2025");
    /// ```
    RecordRef, from DatasetName, from GroupName, from OrganizationName, from UserName
}

/// A record, for calls where CKAN wants to be told whether it gets an id or a name.
///
/// If CKAN gets one where it expects the other, it finds nothing, and usually doesn't report an error. A text that
/// looks like a UUID is taken as an id, and any other text as a name. A [`RecordId`] is always an id.
///
/// ```
/// use ckan::model::RecordKey;
///
/// assert_eq!(
///     RecordKey::from("water"),
///     RecordKey::Name("water".to_owned())
/// );
/// assert_eq!(
///     RecordKey::from("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4"),
///     RecordKey::Id("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4".into())
/// );
/// ```
///
/// The enum is exhaustive: CKAN has no other kind of key.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordKey {
    /// The id.
    Id(RecordId),
    /// The name.
    Name(String),
}

/// Whether a text looks like a UUID: five groups of hexadecimal digits.
fn is_uuid(text: &str) -> bool {
    text.split('-').map(str::len).eq([8, 4, 4, 4, 12]) && text.bytes().all(|byte| byte == b'-' || byte.is_ascii_hexdigit())
}

// No derive can tell an id from a name.
impl From<&str> for RecordKey {
    fn from(text: &str) -> RecordKey {
        RecordKey::from(text.to_owned())
    }
}

// No derive can tell an id from a name.
impl From<&String> for RecordKey {
    fn from(text: &String) -> RecordKey {
        RecordKey::from(text.as_str())
    }
}

// No derive can tell an id from a name.
impl From<String> for RecordKey {
    fn from(text: String) -> RecordKey {
        if is_uuid(&text) { RecordKey::Id(text.into()) } else { RecordKey::Name(text) }
    }
}

// There's no derive for this: the name from a document is copied as text.
impl From<&GroupName> for RecordKey {
    fn from(name: &GroupName) -> RecordKey {
        RecordKey::Name(name.as_str().to_owned())
    }
}

// No derive can convert just one variant.
impl From<RecordId> for RecordKey {
    fn from(id: RecordId) -> RecordKey {
        RecordKey::Id(id)
    }
}

// There's no derive for this: the id is borrowed from a document, which keeps it.
impl From<&RecordId> for RecordKey {
    fn from(id: &RecordId) -> RecordKey {
        RecordKey::Id(id.clone())
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{RecordId, RecordKey};

    #[test]
    fn a_text_is_an_id_only_in_the_form_of_a_uuid() {
        for id in ["1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4", "1DD1CE0F-0F2F-4B0C-B3BA-B2D1D5B1C8E4"] {
            assert_eq!(RecordKey::from(id), RecordKey::Id(id.into()));
        }
        for name in [
            "water",
            "",
            "1dd1ce0f0f2f4b0cb3bab2d1d5b1c8e4",
            "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8eg",
            "1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4-a",
        ] {
            assert_eq!(RecordKey::from(name), RecordKey::Name(name.to_owned()));
        }
        assert_eq!(RecordKey::from(RecordId::from("water")), RecordKey::Id("water".into()));
    }

    #[test]
    fn a_key_says_which_of_the_two_it_is() {
        assert_eq!(serde_json::to_string(&RecordKey::from("water")).unwrap(), r#"{"name":"water"}"#);
        assert_eq!(serde_json::to_string(&RecordKey::Id("a".into())).unwrap(), r#"{"id":"a"}"#);
    }
}
