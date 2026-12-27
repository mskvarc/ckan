//! The two documents a client uses to write a record.

/// Generates the two documents a client uses to write a record, from one list of fields: `$draft`, which is a whole
/// record, and `$changes`, which has only what a patch changes.
///
/// `names` are the names CKAN has rules for. A draft must have them, but a patch can do without. `required`, which can
/// be left out, has the texts that follow the same rule. `values` are fields that can also be cleared, and `settings`
/// are fields that can only be changed. `lists` are fields with several values, which a patch replaces. A field that
/// isn't set isn't sent. The lists of a draft are the exception, because CKAN 2.12 keeps some of the lists it isn't
/// told about, while an older release removes them. `other` takes the fields that a plugin of the site defines.
///
/// In both documents a value is a [`Change`](crate::model::Change), and its setter takes the value, a text for it, or
/// `Change::Clear`. On the wire, clearing is an empty text, which removes the value even where an update keeps what its
/// draft leaves out. The setter of a setting takes anything that converts into it if the field has `#[builder(into)]`.
/// The doc comment and the `#[builder(..)]` before each name end up on that struct.
///
/// `$draft::with` applies a `$changes` to a draft: every field the changes name replaces the one in the draft.
///
/// The file that uses the macro has to import `OtherFields`, and also `List` if it has lists. When a field has a
/// default, `bon` copies its type into the setter's documentation exactly as it's written here, so both types are
/// written without a path.
macro_rules! drafts {
    (
        $(#[doc = $draft_doc:expr])*
        $(#[builder $draft_rule:tt])?
        $draft:ident,
        $(#[doc = $changes_doc:expr])*
        $(#[builder $changes_rule:tt])?
        $changes:ident,
        names { $($(#[doc = $name_doc:expr])* $name:ident: $name_type:ty),* $(,)? }
        $(required { $($(#[doc = $required_doc:expr])* $required:ident: $required_type:ty),* $(,)? })?
        values { $($(#[doc = $doc:expr])* $(#[serde $serde:tt])? $value:ident: $type:ty),* $(,)? }
        settings {
            $($(#[doc = $setting_doc:expr])* $(#[builder $setting_rule:tt])? $(#[serde $setting_serde:tt])? $setting:ident: $setting_type:ty),* $(,)?
        }
        lists { $($(#[doc = $list_doc:expr])* $list:ident: $item:ty),* $(,)? }
    ) => {
        $(#[doc = $draft_doc])*
        #[derive(Debug, Clone, PartialEq, serde::Serialize, bon::Builder)]
        $(#[builder $draft_rule])?
        #[non_exhaustive]
        pub struct $draft {
            $(
                $(#[doc = $name_doc])*
                #[builder(into)]
                $name: $crate::model::Unchecked<$name_type>,
            )*
            $($(
                $(#[doc = $required_doc])*
                #[builder(into)]
                $required: $required_type,
            )*)?
            $(
                $(#[doc = $doc])*
                #[builder(into)]
                $(#[serde $serde])?
                #[serde(skip_serializing_if = "Option::is_none")]
                $value: Option<$crate::model::Change<$type>>,
            )*
            $(
                $(#[doc = $setting_doc])*
                $(#[builder $setting_rule])?
                $(#[serde $setting_serde])?
                #[serde(skip_serializing_if = "Option::is_none")]
                $setting: Option<$setting_type>,
            )*
            $(
                $(#[doc = $list_doc])*
                #[builder(default, into)]
                $list: List<$item>,
            )*
            /// Fields defined by a plugin of the site. CKAN silently drops any that no plugin defines.
            #[builder(default)]
            #[serde(flatten)]
            other: OtherFields,
        }

        impl $draft {
            /// Returns the draft with `changes` made to it.
            ///
            /// Every field the changes name replaces the one in the draft, the way a patch does it with the record. A
            /// list replaces the whole list, and a plugin's field replaces the one with the same name. A value that the
            /// changes clear is sent as an empty text, which removes it even where an update keeps what its draft
            /// leaves out.
            ///
            /// A field can be among the plugin fields in the draft, as a title in several languages is, and also be set
            /// through its own setter in the changes. It then has two values, and the call that sends the draft fails.
            #[must_use]
            pub fn with(self, changes: $changes) -> $draft {
                let other = changes.other.into_members();
                $draft {
                    $($name: changes.$name.unwrap_or(self.$name),)*
                    $($($required: changes.$required.unwrap_or(self.$required),)*)?
                    $($value: changes.$value.or(self.$value),)*
                    $($setting: changes.$setting.or(self.$setting),)*
                    $($list: changes.$list.unwrap_or(self.$list),)*
                    other: other.fold(self.other, |fields, (name, value)| fields.with(&name, value)),
                }
            }
        }

        $(#[doc = $changes_doc])*
        #[derive(Debug, Clone, PartialEq, serde::Serialize, bon::Builder)]
        $(#[builder $changes_rule])?
        #[non_exhaustive]
        pub struct $changes {
            $(
                $(#[doc = $name_doc])*
                #[builder(into)]
                #[serde(skip_serializing_if = "Option::is_none")]
                $name: Option<$crate::model::Unchecked<$name_type>>,
            )*
            $($(
                $(#[doc = $required_doc])*
                #[builder(into)]
                #[serde(skip_serializing_if = "Option::is_none")]
                $required: Option<$required_type>,
            )*)?
            $(
                $(#[doc = $doc])*
                #[builder(into)]
                $(#[serde $serde])?
                #[serde(skip_serializing_if = "Option::is_none")]
                $value: Option<$crate::model::Change<$type>>,
            )*
            $(
                $(#[doc = $setting_doc])*
                $(#[builder $setting_rule])?
                $(#[serde $setting_serde])?
                #[serde(skip_serializing_if = "Option::is_none")]
                $setting: Option<$setting_type>,
            )*
            $(
                $(#[doc = $list_doc])*
                #[builder(into)]
                #[serde(skip_serializing_if = "Option::is_none")]
                $list: Option<List<$item>>,
            )*
            /// Fields defined by a plugin of the site. CKAN silently drops any that no plugin defines.
            #[builder(default)]
            #[serde(flatten)]
            other: OtherFields,
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::model::{Change, DatasetChanges, DatasetDraft, OtherFields, RawJson, ResourceChanges, ResourceDraft, UnwritableError, UserChanges, UserDraft};
    use serde::Serialize;
    use serde_json::{Value, json};

    /// A document as the crate sends it.
    fn sent<T: Serialize>(document: &T) -> Result<Value, UnwritableError> {
        Ok(serde_json::from_str(&RawJson::try_new(document)?.to_string()).unwrap())
    }

    fn dataset() -> DatasetDraft {
        DatasetDraft::builder()
            .name("air-quality-2025")
            .title("Air quality 2025")
            .notes("Hourly means.")
            .version("1.0")
            .owner_org("environment-agency")
            .tags(["air"])
            .extras([("frequency", "hourly")])
            .other(OtherFields::default().with("theme", "air").with("spatial", "north"))
            .build()
            .unwrap()
    }

    #[test]
    fn changes_take_the_place_of_what_they_name_and_leave_the_rest() {
        let changes = DatasetChanges::builder()
            .name("air-quality-2026")
            .title("Air quality 2026")
            .version(Change::Clear)
            .owner_org("ministry")
            .tags(["air", "noise"])
            .other(OtherFields::default().with("theme", "environment").with("stations", 12))
            .build()
            .unwrap();
        assert_eq!(
            sent(&dataset().with(changes)).unwrap(),
            json!({
                "name": "air-quality-2026", "title": "Air quality 2026", "notes": "Hourly means.", "version": "",
                "owner_org": "ministry", "tags": [{ "name": "air" }, { "name": "noise" }], "groups": [],
                "extras": [{ "key": "frequency", "value": "hourly" }], "theme": "environment", "spatial": "north", "stations": 12,
            })
        );
    }

    #[test]
    fn changes_that_name_nothing_leave_a_draft_as_it_is() {
        assert_eq!(dataset().with(DatasetChanges::builder().build().unwrap()), dataset());
        let resource = ResourceDraft::builder().name("Readings").size(4).build();
        // Cloned because the draft is compared with what becomes of it.
        assert_eq!(resource.clone().with(ResourceChanges::builder().build()), resource);
    }

    #[test]
    fn a_list_that_the_changes_empty_is_empty_and_one_they_do_not_name_stays() {
        let changes = DatasetChanges::builder().tags([""; 0]).build().unwrap();
        let written = sent(&dataset().with(changes)).unwrap();
        assert_eq!(
            (&written["tags"], &written["extras"]),
            (&json!([]), &json!([{ "key": "frequency", "value": "hourly" }]))
        );
    }

    #[test]
    fn a_value_is_cleared_with_an_empty_text_whatever_it_is_in_a_draft_too() {
        let cleared = ResourceDraft::builder().name("Readings").size(Change::Clear).build();
        assert_eq!(sent(&cleared).unwrap(), json!({ "name": "Readings", "size": "" }));
        let changes = ResourceChanges::builder().name(Change::Clear).size(8).build();
        assert_eq!(sent(&cleared.with(changes)).unwrap(), json!({ "name": "", "size": 8 }));
    }

    #[test]
    fn changes_reach_a_field_that_a_draft_cannot_do_without() {
        let draft = UserDraft::builder().name("ada").email("ada@example.org").fullname("Ada").build().unwrap();
        let changes = UserChanges::builder().email("ada@example.com").build().unwrap();
        assert_eq!(
            sent(&draft.with(changes)).unwrap(),
            json!({ "name": "ada", "email": "ada@example.com", "fullname": "Ada" })
        );
    }

    #[test]
    fn a_field_that_has_two_values_after_the_changes_is_not_written() {
        let translated = OtherFields::default().with("title", RawJson::try_new(&json!({ "en": "Air" })).unwrap());
        let draft = DatasetDraft::builder().name("air-quality-2025").other(translated).build().unwrap();
        assert_eq!(
            sent(&draft).unwrap(),
            json!({ "name": "air-quality-2025", "tags": [], "groups": [], "extras": [], "title": { "en": "Air" } })
        );
        let changes = DatasetChanges::builder().title("Air").build().unwrap();
        assert!(sent(&draft.with(changes)).is_err());
    }
}
