//! Calls for working with translations of terms.

use crate::{
    client::{Client, ResultOnly},
    http::operation::{
        TermTranslationShow,
        TermTranslationShowAll,
        TermTranslationUpdate,
        TermTranslationUpdateMany,
        builders::{TermTranslationShowAllBuilder, TermTranslationShowBuilder, TermTranslationUpdateBuilder, TermTranslationUpdateManyBuilder},
    },
    model::{List, TermTranslationDraft},
};

/// Calls for working with translations of terms, from [`Client::translations`].
///
/// Each one is a builder that ends with `send()`.
///
/// ```
/// use anyhow::Result;
/// use ckan::{
///     client::{Client, Transport},
///     model::TermTranslationDraft,
/// };
///
/// async fn translate<T: Transport>(client: &Client<T>) -> Result<()> {
///     let water = TermTranslationDraft::builder()
///         .term("water")
///         .lang_code("de")
///         .term_translation("Wasser")
///         .build();
///     client.translations().update(&water).send().await?;
///     for found in client.translations().show(["water"]).send().await? {
///         println!("{}: {}", found.lang_code, found.term_translation);
///     }
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Translations<'c, T, M = ResultOnly> {
    /// The client that sends the calls.
    client: &'c Client<T, M>,
}

impl<'c, T, M> Translations<'c, T, M> {
    /// Calls sent by `client`.
    pub(super) const fn new(client: &'c Client<T, M>) -> Translations<'c, T, M> {
        Translations { client }
    }

    /// Shows the translations of some terms: `term_translation_show`.
    pub fn show(&self, terms: impl Into<List<String>>) -> TermTranslationShowBuilder<&'c Client<T, M>> {
        TermTranslationShow::by(self.client, terms)
    }

    /// Shows the translations of every term: `term_translation_show` with an empty list of terms.
    pub fn show_all(&self) -> TermTranslationShowAllBuilder<&'c Client<T, M>> {
        TermTranslationShowAll::by(self.client)
    }

    /// Saves a term's translation in one language: `term_translation_update`. Sysadmins only.
    pub fn update<'a>(&self, draft: &'a TermTranslationDraft) -> TermTranslationUpdateBuilder<'a, &'c Client<T, M>> {
        TermTranslationUpdate::by(self.client, draft)
    }

    /// Saves several translations, or none if CKAN refuses one: `term_translation_update_many`. Sysadmins only.
    pub fn update_many(&self, drafts: impl Into<List<TermTranslationDraft>>) -> TermTranslationUpdateManyBuilder<&'c Client<T, M>> {
        TermTranslationUpdateMany::by(self.client, drafts)
    }
}
