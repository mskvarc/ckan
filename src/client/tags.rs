//! Calls for working with tags.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        TagAutocomplete,
        TagCreate,
        TagDelete,
        TagList,
        TagListAllFields,
        TagSearch,
        TagShow,
        builders::{TagAutocompleteBuilder, TagCreateBuilder, TagDeleteBuilder, TagListAllFieldsBuilder, TagListBuilder, TagSearchBuilder, TagShowBuilder},
    },
    model::{List, RecordId, TagName, TagRef, Unchecked},
};

/// Calls for working with tags, from [`Client::tags`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// async fn print<T: Transport>(client: &Client<T>) -> Result<()> {
///     for tag in client
///         .tags()
///         .search(["water"])
///         .limit(20)
///         .send()
///         .await?
///         .results
///     {
///         println!("{}", tag.name);
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Tags<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Tags<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Tags<'c, T, M> {
        Tags { client }
    }

    /// Lists the tags' names: `tag_list`.
    pub fn list(&self) -> TagListBuilder<&'c Client<T, M>> {
        TagList::by(self.client)
    }

    /// Lists the tags with their ids and vocabularies: `tag_list` with `all_fields`.
    pub fn list_all_fields(&self) -> TagListAllFieldsBuilder<&'c Client<T, M>> {
        TagListAllFields::by(self.client)
    }

    /// Searches for tags whose name has all of these texts in it: `tag_search`.
    pub fn search(&self, texts: impl Into<List<String>>) -> TagSearchBuilder<&'c Client<T, M>> {
        TagSearch::by(self.client, texts)
    }

    /// Suggests tags that match what a user has typed: `tag_autocomplete`.
    pub fn autocomplete(&self, typed: impl Into<String>) -> TagAutocompleteBuilder<&'c Client<T, M>> {
        TagAutocomplete::by(self.client, typed)
    }

    /// Shows a tag: `tag_show`.
    ///
    /// A name on its own means a free tag. For a tag in a vocabulary, you need the vocabulary or the tag's id.
    pub fn show(&self, tag: impl Into<TagRef>) -> TagShowBuilder<&'c Client<T, M>> {
        TagShow::by(self.client, tag)
    }

    /// Adds a tag to a vocabulary, which you give by its id: `tag_create`. Sysadmins only.
    pub fn create(&self, name: impl Into<Unchecked<TagName>>, vocabulary: impl Into<RecordId>) -> TagCreateBuilder<&'c Client<T, M>> {
        TagCreate::by(self.client, name, vocabulary)
    }

    /// Deletes a tag for good and takes it off every dataset: `tag_delete`. Sysadmins only.
    ///
    /// A name on its own means a free tag. For a tag in a vocabulary, you need the vocabulary or the tag's id.
    pub fn delete(&self, tag: impl Into<TagRef>) -> TagDeleteBuilder<&'c Client<T, M>> {
        TagDelete::by(self.client, tag)
    }
}
