//! What a search for datasets finds.

use crate::model::{Dataset, FacetField, OtherFields, RawJson};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize, de::IgnoredAny};

/// One page of the datasets a search found.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FoundDatasets {
    /// How many datasets the search found across all pages.
    pub count: u64,
    /// The datasets on this page.
    pub results: Vec<Dataset>,
    /// The order of the datasets, the way Solr writes it.
    pub sort: Option<String>,
    /// How the datasets are spread over the values of each field you asked for.
    #[serde(default)]
    pub search_facets: SearchFacets,
    /// The counts from `search_facets`, in the form CKAN has deprecated.
    #[serde(default, rename = "facets")]
    deprecated_facets: IgnoredAny,
    /// The fields that plugins added.
    #[serde(flatten)]
    pub other: OtherFields,
}

/// How the datasets a search found are spread over the values of some fields.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(from = "IndexMap<FacetField, RawJson>")]
#[non_exhaustive]
pub struct SearchFacets {
    /// The fields.
    fields: IndexMap<FacetField, Facet>,
    /// What a plugin put next to them in another shape.
    pub other: IndexMap<FacetField, RawJson>,
}

impl SearchFacets {
    /// Returns the values of `field`, or `None` if it wasn't asked for.
    #[must_use]
    pub fn of(&self, field: &FacetField) -> Option<&Facet> {
        self.fields.get(field)
    }

    /// Returns each field with its values, in the order of the answer.
    pub fn iter(&self) -> impl Iterator<Item = (&FacetField, &Facet)> {
        self.fields.iter()
    }
}

// No derive can tell a facet from what a plugin adds: some portals have lists and tables of their own here.
impl From<IndexMap<FacetField, RawJson>> for SearchFacets {
    fn from(members: IndexMap<FacetField, RawJson>) -> SearchFacets {
        members.into_iter().fold(SearchFacets::default(), |mut facets, (field, json)| {
            // Cloned because reading takes the value apart, and we keep it if it isn't a facet.
            match json.clone().read_exactly() {
                Ok(facet) => facets.fields.insert(field, facet).map(drop),
                Err(_) => facets.other.insert(field, json).map(drop),
            };
            facets
        })
    }
}

/// The values of one field, and how many datasets have each.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Facet {
    /// The field's title.
    pub title: String,
    /// The values, sorted by the text to show, from last to first.
    pub items: Vec<FacetItem>,
}

tolerant_record! {
    /// One value of a field, and how many datasets have it.
    ///
    /// A portal can send something else where CKAN itself has text, such as a title in several languages. If the field
    /// is optional it's `None` here, and you'll find the original value in [`other`](Self::other).
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub struct FacetItem as "FacetItem" {
        /// The value, which is what a filter on the field takes.
        pub name: String,
        /// The text to show, such as an organization's title. CKAN always sends it, but it's `None` on a portal that
        /// has it in several languages.
        pub display_name: Option<String>,
        /// How many datasets have this value.
        pub count: u64,
        /// The fields that plugins added.
        #[serde(flatten)]
        pub other: OtherFields,
    }
}

#[cfg(test)]
mod tests {
    use crate::model::{FacetField, RawJson, SearchFacets};

    #[test]
    fn a_facet_with_a_text_in_several_languages_is_still_one() {
        let facet = concat!(
            r#"{"title":"groups","items":[{"name":"tran","display_name":{"de":"Verkehr","en":"Transport"},"count":2,"share":0.50},"#,
            r#"{"name":"air","display_name":"Air","count":1}]}"#
        );
        let facets: SearchFacets = format!(r#"{{"groups":{facet}}}"#).parse::<RawJson>().unwrap().read_exactly().unwrap();
        assert!(facets.other.is_empty());
        let groups = facets.of(&FacetField::from("groups")).unwrap();
        let [translated, plain] = groups.items.as_slice() else { panic!("{groups:?}") };
        assert_eq!((translated.name.as_str(), &translated.display_name, translated.count), ("tran", &None, 2));
        assert_eq!(
            translated.other.to_string(),
            r#"{"share":0.50,"display_name":{"de":"Verkehr","en":"Transport"}}"#
        );
        assert_eq!((plain.display_name.as_deref(), plain.other.is_empty()), (Some("Air"), true));
        let [written, received] =
            [RawJson::try_new(groups).unwrap().to_string(), facet.to_owned()].map(|text| serde_json::from_str::<serde_json::Value>(&text).unwrap());
        assert_eq!(written, received);
    }
}
