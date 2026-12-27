//! A dataset after a revision.

use crate::model::{OtherFields, ShapeError};
use serde::{Deserialize, de::DeserializeOwned};

/// A dataset after a revision, with the fields you asked for.
///
/// By default all the fields are there, and you can read it into a [`Dataset`](crate::model::Dataset). If you named
/// some fields in the call, read it into a type of your own that has those fields.
///
/// ```
/// use ckan::model::{Dataset, RevisedDataset};
///
/// fn title(revised: &RevisedDataset) -> anyhow::Result<Option<String>> {
///     let dataset: Dataset = revised.read()?;
///     Ok(dataset.title)
/// }
/// # let _ = title;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RevisedDataset {
    /// The fields.
    package: OtherFields,
}

impl RevisedDataset {
    /// Reads the dataset into a type that takes the fields it names and ignores the rest.
    ///
    /// # Errors
    ///
    /// Returns [`ShapeError`] when a field is missing or doesn't have the shape `T` expects.
    pub fn read<T: DeserializeOwned>(&self) -> Result<T, ShapeError> {
        self.package.read()
    }

    /// Returns the names of the fields, in the order of the answer.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.package.names()
    }
}
