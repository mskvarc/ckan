//! Who follows what.

use crate::model::{Dataset, Group, Organization, RawJson, RecordId, ShapeError, User};
use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};

/// One thing a user follows: a dataset, a group, an organization or another user.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Follow {
    /// The user who follows.
    pub follower_id: RecordId,
    /// What the user follows.
    pub object_id: RecordId,
    /// When the user started following it.
    pub datetime: DateTime,
}

/// Something a user follows, of any kind.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Received")]
#[non_exhaustive]
pub struct Followee {
    /// The text to show: a user's full name, the title of anything else, or the name if there is none.
    ///
    /// CKAN takes it from the record. On a portal that has it in several languages it's `None`, and you'll find it in
    /// the record in `object`.
    pub display_name: Option<String>,
    /// What the user follows.
    pub object: Followed,
}

/// What a user follows.
///
/// The enum is `#[non_exhaustive]` because a later release can let users follow something else, which ends up in
/// [`Other`](Self::Other).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Followed {
    /// A user.
    User(Box<User>),
    /// A dataset.
    Dataset(Box<Dataset>),
    /// A group.
    Group(Box<Group>),
    /// An organization.
    Organization(Box<Organization>),
    /// Something else.
    Other {
        /// What the site calls this kind.
        kind: String,
        /// The record.
        object: RawJson,
    },
}

/// A followee as CKAN writes it: the shape of `dict` depends on `type`.
#[derive(Deserialize)]
struct Received {
    /// The kind of record.
    #[serde(rename = "type")]
    kind: String,
    /// The text to show, or whatever a portal has instead.
    display_name: Option<RawJson>,
    /// The record.
    dict: RawJson,
}

impl TryFrom<Received> for Followee {
    type Error = ShapeError;

    fn try_from(received: Received) -> Result<Followee, ShapeError> {
        let Received { kind, display_name, dict } = received;
        let object = match kind.as_str() {
            "user" => Followed::User(dict.read_exactly()?),
            "dataset" => Followed::Dataset(dict.read_exactly()?),
            "group" => Followed::Group(dict.read_exactly()?),
            "organization" => Followed::Organization(dict.read_exactly()?),
            _ => Followed::Other { kind, object: dict },
        };
        Ok(Followee {
            // If it isn't a text, it's in the record too, because that's where CKAN takes it from.
            display_name: display_name.and_then(|shown| shown.read().ok()),
            object,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Followed, Followee, RawJson};

    fn read(text: &str) -> Result<Followee, String> {
        let json: RawJson = text.parse().unwrap();
        json.read_exactly().map_err(|error| error.to_string())
    }

    #[test]
    fn a_kind_the_crate_does_not_know_keeps_its_record() {
        let followee = read(r#"{"type": "showcase", "display_name": "Maps", "dict": {"id": "a", "ratio": 1.50}}"#).unwrap();
        assert_eq!(followee.display_name.as_deref(), Some("Maps"));
        assert_eq!(
            followee.object,
            Followed::Other {
                kind: "showcase".to_owned(),
                object: r#"{"id":"a","ratio":1.50}"#.parse().unwrap()
            }
        );
    }

    #[test]
    fn a_text_to_show_in_several_languages_is_in_the_record() {
        let texts = r#"{"de":"Verkehr","en":"Transport"}"#;
        let group = format!(r#"{{"id":"g","name":"tran","type":"group","display_name":{texts}}}"#);
        let followee = read(&format!(r#"{{"type": "group", "display_name": {texts}, "dict": {group}}}"#)).unwrap();
        assert_eq!(followee.display_name, None);
        let Followed::Group(group) = followee.object else {
            panic!("{:?}", followee.object)
        };
        assert_eq!(group.other.to_string(), format!(r#"{{"display_name":{texts}}}"#));
    }

    #[test]
    fn a_missing_and_a_null_text_to_show_are_none() {
        for shown in ["", r#""display_name": null, "#] {
            let followee = read(&format!(r#"{{"type": "showcase", {shown}"dict": {{"id": "a"}}}}"#)).unwrap();
            assert_eq!(followee.display_name, None);
        }
    }

    #[test]
    fn a_record_of_another_shape_than_its_kind_has_is_refused() {
        assert_eq!(
            read(r#"{"type": "user", "display_name": "Ada", "dict": {"id": "a"}}"#).unwrap_err(),
            "missing field `name`"
        );
    }
}
