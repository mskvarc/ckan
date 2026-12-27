//! `package_revise`: changing a dataset only where, and only if, you say so.

use crate::{
    http::{
        SiteProfile,
        Upload,
        operation::{ActionName, ArgumentName, Arguments, ArgumentsError, Caller, Operation, Requirement, SiteReaction, datasets::field_rules::FieldRules},
    },
    model::{CkanVersion, FieldPath, List, OtherFields, RawJson, RecordKey, ResourceDraft, RevisedDataset, ShapeError},
    seal::Seal,
};
use bon::bon;
use serde::Serialize;

/// Changes a dataset at any depth, and only if it's still what you think it is.
///
/// Calls the `package_revise` action. You need to be allowed to edit the dataset. It can change one field of one
/// resource, add a resource, or upload a file, all in one call that succeeds or fails as a whole. If the dataset
/// doesn't have the values you give in [`matching`](PackageReviseBuilder::matching), it isn't changed, and you get a
/// validation error on `match`. That way, two clients that change the same dataset don't undo each other's work.
///
/// ```
/// use ckan::{
///     http::operation::PackageRevise,
///     model::{FieldPath, ResourceDraft},
/// };
///
/// let resources = FieldPath::from("resources");
/// let revise = PackageRevise::builder("air-quality-2025")
///     .matching("version", "1.0")
///     .update("version", "1.1")
///     .update(resources.nth(0).field("description"), "Hourly means")
///     .remove("notes")
///     .add_resource(
///         ResourceDraft::builder()
///             .url("https://example.org/new.csv")
///             .build(),
///     )
///     .build();
/// # let _ = revise;
/// ```
///
/// A revision starts from the site's search index, so it shares the problems of
/// [`PackagePatch`](crate::http::operation::PackagePatch): it **removes a relationship** that isn't in the index yet,
/// and on CKAN 2.12.2 it moves a dataset back if `package_owner_org_update` has moved it. CKAN 2.12.2 also refuses to
/// replace a resource's file when the site keeps its files in a configured storage.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can add arguments.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct PackageRevise {
    /// The values the dataset has to have, by their flattened keys. One of them is its id or its name, which says which
    /// dataset it is.
    #[serde(flatten)]
    matched: OtherFields,
    /// What's removed and what's kept.
    #[serde(skip_serializing_if = "FieldRules::is_empty")]
    filter: FieldRules,
    /// The new values, by their flattened keys.
    #[serde(flatten)]
    updated: OtherFields,
    /// The resources to add.
    #[serde(rename = "update__resources__extend", skip_serializing_if = "Vec::is_empty")]
    added: Vec<ResourceDraft>,
    /// The fields to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    include: Option<FieldRules>,
    /// The files, each with the flattened key of the resource it's for.
    #[serde(skip)]
    files: Vec<(ArgumentName, Upload)>,
}

#[bon]
impl PackageRevise {
    #[builder(
        start_fn(name = by, vis = "pub(crate)"),
        builder_type(name = PackageReviseBuilder, vis = "pub", doc {
            /// Sets the arguments of the call.
        }),
        state_mod(name = state, vis = "pub(crate)"),
        finish_fn(name = finish, vis = "")
    )]
    fn assemble<C>(
        #[builder(start_fn)] caller: C,
        #[builder(start_fn, into)] dataset: RecordKey,
        #[builder(field)] matched: OtherFields,
        #[builder(field)] filter: FieldRules,
        #[builder(field)] updated: OtherFields,
        #[builder(field)] added: Vec<ResourceDraft>,
        #[builder(field)] files: Vec<(ArgumentName, Upload)>,
        /// The fields of the dataset to return. By default you get all of them.
        #[builder(into)]
        include: Option<List<FieldPath>>,
    ) -> (C, PackageRevise) {
        let matched = match dataset {
            RecordKey::Id(id) => matched.with("match__id", id.as_str()),
            RecordKey::Name(name) => matched.with("match__name", name),
        };
        let include = include.map(|fields| FieldRules::only("package", fields.as_slice()));
        let operation = PackageRevise {
            matched,
            filter,
            updated,
            added,
            include,
            files,
        };
        (caller, operation)
    }

    /// Starts a call that is built but not sent.
    pub fn builder(dataset: impl Into<RecordKey>) -> PackageReviseBuilder<()> {
        PackageRevise::by((), dataset)
    }
}

impl<C, S: state::State> PackageReviseBuilder<C, S> {
    /// Changes the dataset only if the field at `path` has this value.
    ///
    /// If you've read the whole dataset before, the time of its last change is the right value to check:
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::client::{Client, Transport};
    ///
    /// async fn rename<T: Transport>(client: &Client<T>, title: &str) -> Result<()> {
    ///     let datasets = client.datasets();
    ///     let seen = datasets.show("air-quality-2025").send().await?;
    ///     // Fails if somebody else has changed the dataset in the meantime.
    ///     datasets
    ///         .revise(&seen.id)
    ///         .matching("metadata_modified", seen.metadata_modified)
    ///         .update("title", title)
    ///         .send()
    ///         .await?;
    ///     Ok(())
    /// }
    /// ```
    pub fn matching(mut self, path: impl Into<FieldPath>, value: impl Into<RawJson>) -> Self {
        self.matched = self.matched.with(&format!("match__{}", path.into()), value);
        self
    }

    /// Gives the field at `path` this value.
    ///
    /// `metadata_modified` needs CKAN 2.12, and CKAN only takes it from a sysadmin.
    pub fn update(mut self, path: impl Into<FieldPath>, value: impl Into<RawJson>) -> Self {
        self.updated = self.updated.with(&format!("update__{}", path.into()), value);
        self
    }

    /// Adds a resource after the ones the dataset has.
    pub fn add_resource(mut self, resource: impl Into<ResourceDraft>) -> Self {
        self.added.push(resource.into());
        self
    }

    /// Uploads a file for the resource at `path`. That can also be one this call adds: use [`FieldPath::last`] for it.
    pub fn upload(mut self, path: impl Into<FieldPath>, file: Upload) -> Self {
        self.files.push((format!("update__{}__upload", path.into()).into(), file));
        self
    }

    /// Removes the field at `path`, except for what an earlier [`keep`](Self::keep) keeps of it. This happens before
    /// anything is updated.
    ///
    /// What happens to the resources when you remove their whole list, as `resources` or as part of `*`, depends on the
    /// release: CKAN 2.12 keeps them, and an older site removes them. [`FieldPath::all`] below `resources` removes them
    /// on every release, and a [`keep`](Self::keep) of `resources` keeps them.
    ///
    /// Some things stay even if you remove them: a dataset's visibility, and some fields of a resource, such as its
    /// name. [`ResourceUpdate`](crate::http::operation::ResourceUpdate) lists those fields. To remove their value, set
    /// them to an empty text.
    pub fn remove(mut self, path: impl Into<FieldPath>) -> Self {
        self.filter.remove(path.into());
        self
    }

    /// Keeps the field at `path`, even if a later [`remove`](Self::remove) applies to it or to something it's in, such
    /// as `*`, which is every field.
    ///
    /// ```
    /// use ckan::{http::operation::PackageRevise, model::FieldPath};
    ///
    /// // Keeps the dataset's title and the address of its first resource.
    /// let first = FieldPath::from("resources").nth(0);
    /// let revise = PackageRevise::builder("air-quality-2025")
    ///     .keep("title")
    ///     .keep(first.field("url"))
    ///     .remove("*")
    ///     .build();
    /// # let _ = revise;
    /// ```
    ///
    /// Name a list item the same way in both calls: by its id or by its position.
    pub fn keep(mut self, path: impl Into<FieldPath>) -> Self {
        self.filter.keep(path.into());
        self
    }
}

impl<S: state::State> PackageReviseBuilder<(), S> {
    /// Builds the call.
    #[must_use]
    pub fn build(self) -> PackageRevise
    where
        S: state::IsComplete,
    {
        self.finish().1
    }
}

impl<C: Caller, S: state::State> PackageReviseBuilder<C, S> {
    /// Sends the call.
    ///
    /// From a client you get a [`RevisedDataset`]. From one made by [`with_heads`](crate::client::Client::with_heads)
    /// you get an [`Answered<RevisedDataset>`](crate::http::Answered), which has the result, what CKAN sends along with
    /// it, and the head of the response.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`](crate::client::ClientError) when the call isn't sent, or isn't answered with a result.
    pub async fn send(self) -> Result<C::Answer<RevisedDataset>, C::Error>
    where
        S: state::IsComplete,
    {
        let (caller, operation) = self.finish();
        caller.call(Seal::new(), &operation).await
    }
}

impl Operation for PackageRevise {
    type Output = RevisedDataset;

    fn action(&self) -> ActionName {
        ActionName::from_static("package_revise")
    }

    fn arguments(&self, _: &SiteProfile) -> Result<Arguments, ArgumentsError> {
        // Cloned because the request owns what it sends. A copy of a file shares its content.
        let files = self.files.iter().cloned();
        Ok(files.fold(Arguments::try_new(self)?, |arguments, (name, file)| arguments.with_file(name, file)))
    }

    fn requirement(&self) -> Requirement {
        const TIME: &str = "update__metadata_modified";
        let is_set = self.updated.names().any(|name| name == TIME);
        Requirement::any().and(is_set.then(|| Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads).of_argument(TIME)))
    }

    fn read(&self, result: RawJson) -> Result<RevisedDataset, ShapeError> {
        result.read_exactly()
    }
}
