//! One module for each handle, with its operations.

/// Calls for working with datasets.
#[cfg(test)]
#[path = "operations/datasets.rs"]
mod datasets;

/// Calls for working with relationships between datasets.
#[cfg(test)]
#[path = "operations/relationships.rs"]
mod relationships;

/// Calls for working with resources.
#[cfg(test)]
#[path = "operations/resources.rs"]
mod resources;

/// Answers with empty and odd fields.
#[cfg(test)]
#[path = "operations/missing_values.rs"]
mod missing_values;

/// Calls for working with resource views.
#[cfg(test)]
#[path = "operations/resource_views.rs"]
mod resource_views;

/// Calls for working with groups and organizations.
#[cfg(test)]
#[path = "operations/groups.rs"]
mod groups;

/// Calls for working with what belongs to groups, and with collaborators.
#[cfg(test)]
#[path = "operations/members.rs"]
mod members;

/// Calls for working with users and their tokens.
#[cfg(test)]
#[path = "operations/users.rs"]
mod users;

/// Calls for following things, and for seeing who follows what.
#[cfg(test)]
#[path = "operations/follows.rs"]
mod follows;

/// Calls for working with tags and vocabularies, and with translations of terms.
#[cfg(test)]
#[path = "operations/tags.rs"]
mod tags;

/// Calls for working with the files a site stores.
#[cfg(test)]
#[path = "operations/files.rs"]
mod files;

/// Calls for working with background jobs and task statuses.
#[cfg(test)]
#[path = "operations/jobs.rs"]
mod jobs;

/// Calls about the site itself.
#[cfg(test)]
#[path = "operations/site.rs"]
mod site;

/// Calls for reading `DataStore` tables.
#[cfg(test)]
#[path = "operations/datastore_search.rs"]
mod datastore_search;

/// Calls for writing `DataStore` tables.
#[cfg(test)]
#[path = "operations/datastore.rs"]
mod datastore;

/// Calls for loading files into tables.
#[cfg(test)]
#[path = "operations/datapusher.rs"]
mod datapusher;

/// Calls for reading and managing activity streams.
#[cfg(test)]
#[path = "operations/activities.rs"]
mod activities;
