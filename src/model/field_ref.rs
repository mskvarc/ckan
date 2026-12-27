//! A field of a table, as you name it in a call.

use crate::model::FieldName;
use std::borrow::Borrow;

text_name! {
    /// A field of a table by its name, for naming it in a query or finding it in a record.
    ///
    /// The name isn't checked, because a table also has fields that you can't create yourself, such as `_id`, which
    /// CKAN gives every record.
    ///
    /// ```
    /// use ckan::model::{FieldName, FieldRef};
    ///
    /// let name: FieldName = "station".parse()?;
    /// assert_eq!(FieldRef::from(&name), FieldRef::from("station"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    FieldRef
}

// There's no derive for this: the text moves from one name into the other.
impl From<FieldName> for FieldRef {
    fn from(name: FieldName) -> FieldRef {
        FieldRef::from(name.as_str())
    }
}

// There's no derive for this: the text is copied, and the document it's borrowed from keeps its own.
impl From<&FieldName> for FieldRef {
    fn from(name: &FieldName) -> FieldRef {
        FieldRef::from(name.as_str())
    }
}

// There's no derive for this: a record looks up a field by its text, which has the same hash as the name.
impl Borrow<str> for FieldRef {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}
