//! Records that a portal can give a different shape than CKAN does.

use crate::model::{
    OtherFields,
    RawJson,
    any_json::read_object,
    exact_writer::{Unwritten, write},
    json_reader::{JsonReader, UnreadableError},
};
use jstrict::Value as Json;
use serde::{Deserializer, Serialize, Serializer, de::Error as ReadError, ser::Error as WriteError};
use std::mem;

/// Generates `pub struct $name`, a record that stays readable when a portal puts something of another kind in a field.
///
/// A plugin can return a title in several languages, as an object. A value like that is kept in `other` under the
/// field's name, and the field is `None`. This works for every field that can be `None`. A list, or a field that's
/// always there, has no way to say that it wasn't read, so the record is then an error that names the field.
///
/// `$text` is the struct's name again, as text. Write the fields as in any struct that derives `Serialize` and
/// `Deserialize`, and include `other` with `#[serde(flatten)]`. The attributes and the doc comment written first go on
/// the struct.
macro_rules! tolerant_record {
    (
        $(#[$meta:meta])*
        pub struct $name:ident as $text:literal {
            $($(#[doc = $doc:expr])* $(#[serde $rule:tt])? pub $field:ident: $type:ty),* $(,)?
        }
    ) => {
        $(#[$meta])*
        pub struct $name {
            $($(#[doc = $doc])* pub $field: $type,)*
        }

        const _: () = {
            /// The fields as they're read and written when they all have the shape CKAN gives them.
            #[derive(serde::Serialize, serde::Deserialize)]
            #[serde(remote = $text)]
            struct Fields {
                $($(#[serde $rule])? $field: $type,)*
            }

            /// A record that's written from its fields.
            struct Strict<'r>(&'r $name);

            // There's no derive for this: the fields belong to another struct.
            impl serde::Serialize for Strict<'_> {
                fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    Fields::serialize(self.0, serializer)
                }
            }

            impl $crate::model::tolerant_record::Tolerant for $name {
                fn read_strictly(json: $crate::model::json_reader::JsonReader<'_>) -> Result<$name, $crate::model::json_reader::UnreadableError> {
                    Fields::deserialize(json)
                }

                fn strict(&self) -> impl serde::Serialize {
                    Strict(self)
                }

                fn other(&mut self) -> &mut $crate::model::OtherFields {
                    &mut self.other
                }
            }

            // No derive can keep a value that its field can't take.
            impl<'de> serde::Deserialize<'de> for $name {
                fn deserialize<D: serde::Deserializer<'de>>(json: D) -> Result<$name, D::Error> {
                    $crate::model::tolerant_record::read(json)
                }
            }

            // No derive can write a value back where its field couldn't take it.
            impl serde::Serialize for $name {
                fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                    $crate::model::tolerant_record::write_whole(self, serializer)
                }
            }
        };
    };
}

/// A record made by [`tolerant_record!`].
pub(super) trait Tolerant: Sized {
    /// Reads the record if every field has the shape CKAN gives it.
    fn read_strictly(json: JsonReader<'_>) -> Result<Self, UnreadableError>;

    /// The record as its fields have it. A value in [`other`](Self::other) can share its name with an empty field.
    fn strict(&self) -> impl Serialize;

    /// The fields the record has no member for.
    fn other(&mut self) -> &mut OtherFields;
}

/// A value that its field can't take.
struct Odd {
    /// The field's name.
    name: String,
    /// The value.
    value: Json,
    /// Why the field can't take it.
    reason: UnreadableError,
}

/// Reads a record. A value that its field can't take is kept among the other fields.
pub(super) fn read<'de, T: Tolerant, D: Deserializer<'de>>(json: D) -> Result<T, D::Error> {
    read_members(Json::Object(read_object(json)?)).map_err(D::Error::custom)
}

/// Reads a record from an object. If a field can't take its value, the value is taken out and `null` goes in its place.
fn read_members<T: Tolerant>(mut json: Json) -> Result<T, UnreadableError> {
    let mut odd: Vec<Odd> = Vec::new();
    loop {
        let reason = match T::read_strictly(JsonReader::exact(&json)) {
            Ok(record) => return with_odd(record, odd),
            Err(reason) => reason,
        };
        let Some(name) = reason.member().map(str::to_owned) else {
            return Err(reason);
        };
        // If a field can't take `null` either, the record can't do without it.
        if let Some(position) = odd.iter().position(|odd| odd.name == name) {
            return Err(odd.swap_remove(position).reason);
        }
        let Some(member) = json.as_object_mut().and_then(|members| members.get_last_mut(&name)) else {
            return Err(reason);
        };
        let value = mem::replace(member, Json::Null);
        odd.push(Odd { name, value, reason });
    }
}

/// Adds to the record the values that its fields couldn't take. Each of those fields has to be empty, because a record
/// has to show when something wasn't read, and a field that reads `null` as some default doesn't show it.
fn with_odd<T: Tolerant>(mut record: T, odd: Vec<Odd>) -> Result<T, UnreadableError> {
    if odd.is_empty() {
        return Ok(record);
    }
    let written = write(&record.strict()).map_err(UnreadableError::custom)?;
    for Odd { name, value, reason } in odd {
        if !written.as_object().is_some_and(|members| members.get_all(&name).all(Json::is_null)) {
            return Err(reason);
        }
        let other = record.other();
        *other = mem::take(other).with(&name, RawJson::from_json(value));
    }
    Ok(record)
}

/// Writes a record, with the values that its fields couldn't take back in their place.
pub(super) fn write_whole<T: Tolerant, S: Serializer>(record: &T, serializer: S) -> Result<S::Ok, S::Error> {
    let written: Result<Json, Unwritten> = write(&record.strict());
    RawJson::from_json(written.map_err(S::Error::custom)?).serialize(serializer)
}

#[cfg(test)]
mod tests {
    use crate::model::{Dataset, FoundDatasets, Group, Organization, RawJson, Resource, ResourceDraft, ShapeError};
    use serde::Deserialize;
    use serde_json::Value as Json;
    use std::slice;

    /// A dataset with this `title` and these `resources`.
    fn dataset(title: &str, resources: &str) -> String {
        format!(
            r#"{{"id":"a","name":"air","title":{title},"notes":null,"url":null,"version":null,"author":null,"author_email":null,
                "maintainer":null,"maintainer_email":null,"license_id":null,"license_title":null,"isopen":true,"private":false,
                "type":"dataset","owner_org":null,"organization":null,"creator_user_id":null,"metadata_created":null,
                "metadata_modified":"2025-01-01T00:00:00","num_resources":0,"num_tags":0,"resources":{resources},"tags":[],
                "groups":[],"extras":[],"relationships_as_subject":[],"relationships_as_object":[],"theme":"x"}}"#
        )
    }

    /// A resource with this `name`, and with `url` as its address.
    fn resource(name: &str, url: &str) -> String {
        format!(r#"{{"id":"r","package_id":"a","position":0,"url":{url},"name":{name},"state":"active"}}"#)
    }

    /// A page with these datasets.
    fn page(datasets: &[String]) -> Result<FoundDatasets, ShapeError> {
        let page = format!(r#"{{"count":{},"results":[{}]}}"#, datasets.len(), datasets.join(","));
        page.parse::<RawJson>().unwrap().read_exactly()
    }

    #[test]
    fn a_title_in_several_languages_does_not_make_a_page_unreadable() {
        /// How one portal writes a title.
        #[derive(Deserialize)]
        struct Translated {
            title: Title,
        }
        #[derive(Deserialize)]
        struct Title {
            fr: String,
        }
        let titles = r#"{"en":"Air","fr":"Qualité de l'air"}"#;
        let found = page(&[dataset(r#""Air""#, "[]"), dataset(titles, "[]")]).unwrap();
        assert_eq!(found.results[0].title.as_deref(), Some("Air"));
        assert_eq!(found.results[1].title, None);
        let names: Vec<&str> = found.results[1].other.names().collect();
        assert_eq!(names, ["theme", "title"]);
        assert_eq!(found.results[1].other.read::<Translated>().unwrap().title.fr, "Qualité de l'air");
    }

    #[test]
    fn a_portal_with_every_text_in_several_languages_is_read_and_written() {
        let texts = r#"{"de":"Verkehr","en":"Transport"}"#;
        let resource = resource(texts, r#""a.csv""#).replace(
            r#""state""#,
            &format!(r#""description":{texts},"display_name":{texts},"title":{texts},"state""#),
        );
        let group = format!(r#"[{{"id":"g","name":"tran","title":"{{}}","display_name":{texts},"description":{texts},"image_display_url":""}}]"#);
        let organization = format!(
            r#"{{"id":"o","name":"office","title":{texts},"description":{texts},"image_url":"","created":null,"state":"active",
                "type":"organization","is_organization":true,"approval_status":"approved","display_name":{texts}}}"#
        );
        let text = dataset(texts, &format!("[{resource}]"))
            .replace(r#""groups":[]"#, &format!(r#""groups":{group}"#))
            .replace(r#""organization":null"#, &format!(r#""organization":{organization}"#))
            .replace(r#""theme":"x""#, &format!(r#""display_name":{texts},"keywords":{{"de":["Bus"],"en":["bus"]}}"#));
        let found = page(slice::from_ref(&text)).unwrap();

        let group = &found.results[0].groups[0];
        assert_eq!((group.name.as_str(), &group.display_name, &group.description), ("tran", &None, &None));
        assert_eq!(group.other.to_string(), format!(r#"{{"display_name":{texts},"description":{texts}}}"#));
        let written = RawJson::try_new(&found.results[0]).unwrap().to_string();
        assert_eq!(page(slice::from_ref(&written)).unwrap(), found);
        let [sent, received] = [&written, &text].map(|text| serde_json::from_str::<Json>(text).unwrap());
        for field in ["title", "groups", "organization", "keywords", "display_name"] {
            assert_eq!(sent[field], received[field], "{field}");
        }
    }

    #[test]
    fn a_record_is_written_as_it_was_read() {
        let text = dataset(r#"{"en":"Air"}"#, "[]");
        let read: Dataset = text.parse::<RawJson>().unwrap().read_exactly().unwrap();
        let written = RawJson::try_new(&read).unwrap();
        assert_eq!(written.to_string(), text.split_whitespace().collect::<String>());
        assert_eq!(serde_json::from_str::<Dataset>(&serde_json::to_string(&read).unwrap()).unwrap(), read);
    }

    #[test]
    fn a_draft_of_a_resource_sends_back_what_its_fields_could_not_take() {
        let read: Resource = resource(r#"{"en":"Readings"}"#, r#""a.csv""#)
            .parse::<RawJson>()
            .unwrap()
            .read_exactly()
            .unwrap();
        assert_eq!(read.name, None);
        let draft = RawJson::try_new(&ResourceDraft::from(read)).unwrap().to_string();
        assert!(draft.contains(r#""name":{"en":"Readings"}"#), "{draft}");
    }

    #[test]
    fn a_field_that_is_always_there_is_an_error_that_says_where_it_is() {
        let faulty = |dataset: String| page(&[self::dataset("null", "[]"), dataset]).unwrap_err().to_string();
        assert_eq!(
            faulty(dataset("null", &format!("[{}]", resource("null", "7")))),
            "results[1]: resources[0]: url: a number stands in the place of a string"
        );
        assert_eq!(
            faulty(dataset("{}", "{}").replace(r#""isopen":true"#, r#""isopen":"yes""#)),
            "results[1]: isopen: a text stands in the place of a boolean"
        );
        assert_eq!(faulty(dataset("null", "[]").replace(r#""id":"a","#, "")), "results[1]: missing field `id`");
    }

    #[test]
    fn a_field_that_reads_null_as_a_default_does_not_hide_that_it_was_not_read() {
        let hidden = dataset("null", "[]").replace(r#""private":false"#, r#""private":"yes""#);
        let error = page(&[hidden]).unwrap_err();
        assert_eq!(error.to_string(), "results[0]: private: a text stands in the place of a boolean");
    }

    #[test]
    fn a_list_that_cannot_be_read_is_not_taken_for_an_empty_one() {
        let error = page(&[dataset("null", r#"{"a.csv":1}"#)]).unwrap_err();
        assert_eq!(error.to_string(), "results[0]: resources: an object stands in the place of a sequence");
    }

    #[test]
    fn a_group_keeps_what_its_fields_cannot_take_too() {
        let group = r#"{"id":"g","name":"water","title":{"en":"Water"},"display_name":"Water","description":["Rivers"],"type":"group"}"#;
        let group: Group = group.parse::<RawJson>().unwrap().read_exactly().unwrap();
        assert_eq!((group.title, group.description), (None, None));
        assert_eq!(group.other.to_string(), r#"{"title":{"en":"Water"},"description":["Rivers"]}"#);
    }

    #[test]
    fn a_group_and_an_organization_can_have_a_display_name_in_several_languages() {
        let text = |kind: &str| {
            format!(r#"{{"id":"g","name":"water","display_name":{{"en":"Water"}},"type":"{kind}"}}"#)
                .parse::<RawJson>()
                .unwrap()
        };
        let group: Group = text("group").read_exactly().unwrap();
        assert_eq!(
            (group.display_name, group.other.to_string()),
            (None, r#"{"display_name":{"en":"Water"}}"#.to_owned())
        );
        let organization: Organization = text("organization").read_exactly().unwrap();
        assert_eq!(
            (organization.display_name, organization.other.to_string()),
            (None, r#"{"display_name":{"en":"Water"}}"#.to_owned())
        );
    }
}
