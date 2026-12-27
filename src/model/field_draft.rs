//! The fields of a table, as a client writes them.

use crate::model::{DraftError, Field, FieldInfo, FieldName, FieldType, OtherFields, Unchecked};
use serde::Serialize;

/// A field of a table, as a client writes it.
///
/// Make one from a name and a type, or use the builder if you have more to say.
///
/// ```
/// use ckan::model::{FieldDraft, FieldInfo, FieldType};
///
/// let station = FieldDraft::from(("station", FieldType::Text));
/// let reading = FieldDraft::builder("reading")
///     .field_type(FieldType::Numeric)
///     .info(FieldInfo::builder().label("Reading").build())
///     .build()?;
/// assert_eq!(
///     serde_json::to_string(&[station, reading])?,
///     concat!(
///         r#"[{"id":"station","type":"text"},"#,
///         r#"{"id":"reading","type":"numeric","info":{"label":"Reading"}}]"#
///     )
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// A [`Field`] converts into a draft that keeps what a client can set. CKAN creates the field `_id` itself, and refuses
/// it here.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, bon::Builder)]
#[builder(finish_fn(name = finish, vis = ""))]
#[non_exhaustive]
pub struct FieldDraft {
    /// The name.
    #[builder(start_fn, into)]
    id: Unchecked<FieldName>,
    /// What the field holds. If you don't give a type for a new field, CKAN guesses it from the first record, and
    /// refuses the call if it can't. If the field is already there, its type stays as it is, whatever you give here,
    /// and CKAN doesn't report an error.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    field_type: Option<FieldType>,
    /// What the data dictionary says about the field. This replaces everything it says now. If you leave it out, that
    /// stays.
    #[serde(skip_serializing_if = "Option::is_none")]
    info: Option<FieldInfo>,
    /// Fields defined by a plugin of the site, such as those of the bundled `tabledesigner`.
    #[builder(default)]
    #[serde(flatten)]
    other: OtherFields,
}

impl<S: field_draft_builder::State> FieldDraftBuilder<S> {
    /// Checks the name and builds the field.
    ///
    /// # Errors
    ///
    /// Returns [`DraftError`] when the name can't be a field's name.
    pub fn build(self) -> Result<FieldDraft, DraftError>
    where
        S: field_draft_builder::IsComplete,
    {
        let draft = self.finish();
        DraftError::unless_none(draft.id.refused().into_iter())?;
        Ok(draft)
    }
}

// No derive can make a field from a name and a type.
impl<N: Into<Unchecked<FieldName>>> From<(N, FieldType)> for FieldDraft {
    fn from((id, field_type): (N, FieldType)) -> FieldDraft {
        FieldDraft {
            id: id.into(),
            field_type: Some(field_type),
            info: None,
            other: OtherFields::default(),
        }
    }
}

// No derive can leave out what only the site writes.
impl From<Field> for FieldDraft {
    fn from(field: Field) -> FieldDraft {
        FieldDraft {
            id: field.id.into(),
            field_type: Some(field.field_type),
            info: field.info,
            other: field.other,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{Field, FieldDraft, FieldType, NameError, RawJson};

    #[test]
    fn a_name_that_ckan_does_not_take_is_refused_when_the_field_is_built_or_written() {
        let refused = FieldDraft::builder("_reading").build().unwrap_err();
        assert_eq!(refused.names()[0].source, NameError::Underscore);
        assert!(serde_json::to_string(&FieldDraft::from(("_reading", FieldType::Text))).is_err());
    }

    #[test]
    fn a_field_of_a_site_becomes_a_draft_without_its_schema() {
        let field: RawJson = concat!(
            r#"{"id":"a","type":"nested","info":{"label":"A"},"tdtype":"json","#,
            r#""schema":{"native_type":"nested","notnull":false,"index_name":null,"is_index":false,"uniquekey":false}}"#
        )
        .parse()
        .unwrap();
        let draft = FieldDraft::from(field.read_exactly::<Field>().unwrap());
        assert_eq!(
            serde_json::to_string(&draft).unwrap(),
            r#"{"id":"a","type":"json","info":{"label":"A"},"tdtype":"json"}"#
        );
    }
}
