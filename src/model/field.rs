//! The fields of a table, as a site returns them.

use crate::model::{FieldName, FieldType, OtherFields};
use serde::{Deserialize, Serialize};

/// A field of a table.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Field {
    /// The name, which CKAN calls the id. A search also returns `_id`, the number CKAN gives every record, and `rank`,
    /// which says how well a record matches a text.
    pub id: FieldName,
    /// What the field holds.
    #[serde(rename = "type")]
    pub field_type: FieldType,
    /// What the resource's data dictionary says about the field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub info: Option<FieldInfo>,
    /// How the database stores the field. Only `datastore_info` returns this.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<FieldSchema>,
    /// The fields that plugins added, such as those of the bundled `tabledesigner`.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// What a resource's data dictionary says about a field, for people to read.
///
/// ```
/// use ckan::model::FieldInfo;
///
/// let info = FieldInfo::builder()
///     .label("Reading")
///     .notes("Hourly mean, in micrograms per cubic metre")
///     .build();
/// assert_eq!(
///     serde_json::to_string(&info)?,
///     r#"{"label":"Reading","notes":"Hourly mean, in micrograms per cubic metre"}"#
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// CKAN takes any JSON object here, so a site can have a label that isn't a text. In that case you'll find it in
/// `other`.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize, bon::Builder)]
#[serde(from = "OtherFields")]
#[non_exhaustive]
pub struct FieldInfo {
    /// The label, which stands in for the name.
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The description, in Markdown.
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// The type the `DataPusher` gives the field when it loads the file again, instead of the one it guesses: `text`,
    /// `numeric` or `timestamp`.
    #[builder(into)]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_override: Option<String>,
    /// Everything else, such as a label in another language.
    #[builder(default)]
    #[serde(flatten)]
    pub other: OtherFields,
}

// No derive can leave a value where it is when it isn't a text.
impl From<OtherFields> for FieldInfo {
    fn from(mut other: OtherFields) -> FieldInfo {
        FieldInfo {
            label: other.take_text("label"),
            notes: other.take_text("notes"),
            type_override: other.take_text("type_override"),
            other,
        }
    }
}

/// How the database stores a field.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FieldSchema {
    /// The type in the database's own words, such as `timestamp without time zone`.
    pub native_type: String,
    /// Whether every record has a value.
    pub notnull: bool,
    /// The index the field is in, or one of them if there are several.
    pub index_name: Option<String>,
    /// Whether the field is in an index, including the primary key's.
    pub is_index: bool,
    /// Whether the database itself has a unique constraint on the field. In the `DataStore` a table's primary key is an
    /// index, so its fields say no here.
    pub uniquekey: bool,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

#[cfg(test)]
mod tests {
    use crate::model::{Field, RawJson};

    #[test]
    fn a_data_dictionary_with_values_that_are_no_texts_is_read() {
        let text = r#"{"id":"a","type":"text","info":{"label":5,"notes":null,"type_override":"text","label_fr":"b"}}"#;
        let field: Field = text.parse::<RawJson>().unwrap().read_exactly().unwrap();
        let info = field.info.as_ref().unwrap();
        assert_eq!((&info.label, &info.notes, info.type_override.as_deref()), (&None, &None, Some("text")));
        assert_eq!(info.other.to_string(), r#"{"label":5,"notes":null,"label_fr":"b"}"#);
    }
}
