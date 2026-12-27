//! A dataset that matches what a user typed.

use crate::model::DatasetName;
use serde::Deserialize;

/// A dataset that matches what a user typed.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[non_exhaustive]
pub struct DatasetSuggestion {
    /// The dataset's name.
    pub name: DatasetName,
    /// Its title.
    pub title: Option<String>,
    /// The field that matches.
    pub match_field: MatchedField,
    /// The text to show: the name, or the title with the name in brackets.
    pub match_displayed: String,
}

/// The dataset field that matches what a user typed.
///
/// The enum is exhaustive: CKAN doesn't look at any other field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchedField {
    /// The name.
    Name,
    /// The title.
    Title,
}
