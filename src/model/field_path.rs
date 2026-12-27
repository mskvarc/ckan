//! Where a field is in a dataset.

use crate::model::RecordId;

text_name! {
    /// Where a field is in a dataset, for a call that changes or removes single fields.
    ///
    /// A text is the name of a field of the dataset itself. From there, the methods take you to the items of a list and
    /// to their fields.
    ///
    /// ```
    /// use ckan::model::{FieldPath, RecordId};
    ///
    /// let resource = RecordId::from("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4");
    /// let description = FieldPath::from("resources")
    ///     .item(&resource)
    ///     .field("description");
    /// assert_eq!(
    ///     description.to_string(),
    ///     "resources__1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4__description"
    /// );
    /// assert_eq!(
    ///     FieldPath::from("resources").last().to_string(),
    ///     "resources__-1"
    /// );
    /// ```
    FieldPath
}

impl FieldPath {
    /// Goes on to the field `name` of the record this path leads to.
    #[must_use]
    pub fn field(&self, name: &str) -> FieldPath {
        self.then(name)
    }

    /// Goes on to the item with this `id` in the list this path leads to.
    #[must_use]
    pub fn item(&self, id: &RecordId) -> FieldPath {
        self.then(id.as_str())
    }

    /// Goes on to the item at `index`, counted from 0, in the list this path leads to.
    #[must_use]
    pub fn nth(&self, index: usize) -> FieldPath {
        self.then(&index.to_string())
    }

    /// Goes on to the last item of the list this path leads to.
    #[must_use]
    pub fn last(&self) -> FieldPath {
        self.then("-1")
    }

    /// Goes on to everything one level below this path, for a call that keeps, removes or returns fields.
    ///
    /// This has to be the last step of a path, because CKAN doesn't read what follows it: a path to one field of every
    /// resource would lead to every resource as a whole. A call with such a path isn't sent.
    #[must_use]
    pub fn all(&self) -> FieldPath {
        self.then("*")
    }

    /// Returns the path with another step, which CKAN separates with two underscores.
    pub(crate) fn then(&self, step: &str) -> FieldPath {
        FieldPath::from(format!("{self}__{step}"))
    }
}
