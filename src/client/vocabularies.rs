//! Calls for working with tag vocabularies.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        VocabularyCreate,
        VocabularyDelete,
        VocabularyList,
        VocabularyShow,
        VocabularyUpdate,
        builders::{VocabularyCreateBuilder, VocabularyDeleteBuilder, VocabularyListBuilder, VocabularyShowBuilder, VocabularyUpdateBuilder},
    },
    model::{Unchecked, VocabularyName, VocabularyRef},
};

/// Calls for working with tag vocabularies, from [`Client::vocabularies`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::client::{Client, Transport};
///
/// /// Deletes a vocabulary. Its tags have to go first.
/// async fn delete<T: Transport>(client: &Client<T>) -> Result<()> {
///     for tag in client.vocabularies().show("genres").send().await?.tags {
///         client.tags().delete(tag.id).send().await?;
///     }
///     client.vocabularies().delete("genres").send().await?;
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Vocabularies<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Vocabularies<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Vocabularies<'c, T, M> {
        Vocabularies { client }
    }

    /// Lists the vocabularies with all their tags: `vocabulary_list`.
    pub fn list(&self) -> VocabularyListBuilder<&'c Client<T, M>> {
        VocabularyList::by(self.client)
    }

    /// Shows a vocabulary with all its tags: `vocabulary_show`.
    pub fn show(&self, vocabulary: impl Into<VocabularyRef>) -> VocabularyShowBuilder<&'c Client<T, M>> {
        VocabularyShow::by(self.client, vocabulary)
    }

    /// Creates a vocabulary: `vocabulary_create`. Sysadmins only.
    pub fn create(&self, name: impl Into<Unchecked<VocabularyName>>) -> VocabularyCreateBuilder<&'c Client<T, M>> {
        VocabularyCreate::by(self.client, name)
    }

    /// Changes a vocabulary's name or tags: `vocabulary_update`. Sysadmins only.
    ///
    /// The tags are replaced, and any tag that isn't in the new list is deleted. On CKAN 2.12.2, datasets keep showing
    /// such a tag and can bring it back. To delete a tag on any release, use `tags().delete(..)`.
    pub fn update(&self, vocabulary: impl Into<VocabularyRef>) -> VocabularyUpdateBuilder<&'c Client<T, M>> {
        VocabularyUpdate::by(self.client, vocabulary)
    }

    /// Deletes a vocabulary that has no tags: `vocabulary_delete`. Sysadmins only.
    ///
    /// As long as it has a tag, CKAN fails with an `Internal` error.
    pub fn delete(&self, vocabulary: impl Into<VocabularyRef>) -> VocabularyDeleteBuilder<&'c Client<T, M>> {
        VocabularyDelete::by(self.client, vocabulary)
    }
}
