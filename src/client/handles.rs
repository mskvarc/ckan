//! A client's handles, each with the calls for one kind of record.

use crate::client::{
    Activities,
    ApiTokens,
    Client,
    Collaborators,
    Datapusher,
    Datasets,
    Datastore,
    Files,
    Follows,
    Groups,
    Jobs,
    Members,
    Organizations,
    Relationships,
    ResourceViews,
    Resources,
    Site,
    Tags,
    TaskStatuses,
    Translations,
    Users,
    Vocabularies,
};

impl<T, M> Client<T, M> {
    /// Calls for working with datasets.
    #[must_use]
    pub const fn datasets(&self) -> Datasets<'_, T, M> {
        Datasets::new(self)
    }

    /// Calls for working with relationships between datasets.
    #[must_use]
    pub const fn relationships(&self) -> Relationships<'_, T, M> {
        Relationships::new(self)
    }

    /// Calls for working with resources, and for downloading their files.
    #[must_use]
    pub const fn resources(&self) -> Resources<'_, T, M> {
        Resources::new(self)
    }

    /// Calls for working with resource views.
    #[must_use]
    pub const fn resource_views(&self) -> ResourceViews<'_, T, M> {
        ResourceViews::new(self)
    }

    /// Calls for working with groups.
    #[must_use]
    pub const fn groups(&self) -> Groups<'_, T, M> {
        Groups::new(self)
    }

    /// Calls for working with organizations.
    #[must_use]
    pub const fn organizations(&self) -> Organizations<'_, T, M> {
        Organizations::new(self)
    }

    /// Calls for working with what belongs to groups and organizations.
    #[must_use]
    pub const fn members(&self) -> Members<'_, T, M> {
        Members::new(self)
    }

    /// Calls for working with users.
    #[must_use]
    pub const fn users(&self) -> Users<'_, T, M> {
        Users::new(self)
    }

    /// Calls for working with a dataset's collaborators.
    #[must_use]
    pub const fn collaborators(&self) -> Collaborators<'_, T, M> {
        Collaborators::new(self)
    }

    /// Calls for working with API tokens.
    #[must_use]
    pub const fn api_tokens(&self) -> ApiTokens<'_, T, M> {
        ApiTokens::new(self)
    }

    /// Calls for following things, and for seeing who follows what.
    #[must_use]
    pub const fn follows(&self) -> Follows<'_, T, M> {
        Follows::new(self)
    }

    /// Calls for working with tags.
    #[must_use]
    pub const fn tags(&self) -> Tags<'_, T, M> {
        Tags::new(self)
    }

    /// Calls for working with tag vocabularies.
    #[must_use]
    pub const fn vocabularies(&self) -> Vocabularies<'_, T, M> {
        Vocabularies::new(self)
    }

    /// Calls for working with translations of terms.
    #[must_use]
    pub const fn translations(&self) -> Translations<'_, T, M> {
        Translations::new(self)
    }

    /// Calls for working with the files a site stores. They need CKAN 2.12.
    #[must_use]
    pub const fn files(&self) -> Files<'_, T, M> {
        Files::new(self)
    }

    /// Calls for working with `DataStore` tables. They need the `datastore` plugin.
    #[must_use]
    pub const fn datastore(&self) -> Datastore<'_, T, M> {
        Datastore::new(self)
    }

    /// Calls for loading files into tables. They need the `datapusher` plugin.
    #[must_use]
    pub const fn datapusher(&self) -> Datapusher<'_, T, M> {
        Datapusher::new(self)
    }

    /// Calls for reading and managing activity streams. They need the `activity` plugin.
    #[must_use]
    pub const fn activities(&self) -> Activities<'_, T, M> {
        Activities::new(self)
    }

    /// Calls for working with background jobs.
    #[must_use]
    pub const fn jobs(&self) -> Jobs<'_, T, M> {
        Jobs::new(self)
    }

    /// Calls for working with task statuses, which say what became of a task.
    #[must_use]
    pub const fn task_statuses(&self) -> TaskStatuses<'_, T, M> {
        TaskStatuses::new(self)
    }

    /// Calls about the site itself.
    #[must_use]
    pub const fn site(&self) -> Site<'_, T, M> {
        Site::new(self)
    }
}
