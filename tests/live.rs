//! Tests against the running test sites, one site for each supported release.
//!
//! Every test is marked as ignored, so a plain `cargo test` doesn't need a site.

/// The supported releases.
#[cfg(test)]
#[path = "support/release.rs"]
mod release;

/// A large file that's never in memory as a whole.
#[cfg(test)]
#[path = "support/pieces.rs"]
mod pieces;

/// A test site, and the records it was seeded with.
#[cfg(test)]
#[path = "live/site.rs"]
mod site;

/// The sites themselves: each runs its release, knows its actions, and has its records and users.
#[cfg(test)]
#[path = "live/readiness.rs"]
mod readiness;

/// The site's status, its release and plugins, the token, and the errors.
#[cfg(test)]
#[path = "live/wire_core.rs"]
mod wire_core;

/// Datasets: reading and writing.
#[cfg(test)]
#[path = "live/datasets.rs"]
mod datasets;

/// Datasets: searching, listing and paging.
#[cfg(test)]
#[path = "live/dataset_search.rs"]
mod dataset_search;

/// Relationships between datasets.
#[cfg(test)]
#[path = "live/relationships.rs"]
mod relationships;

/// Resources, with their files and downloads.
#[cfg(test)]
#[path = "live/resources.rs"]
mod resources;

/// Resource views.
#[cfg(test)]
#[path = "live/resource_views.rs"]
mod resource_views;

/// A user for a test, and an image.
#[cfg(test)]
#[path = "live/people.rs"]
mod people;

/// What groups and organizations have in common.
#[cfg(test)]
#[path = "live/groups.rs"]
mod groups;

/// What only one of the two has.
#[cfg(test)]
#[path = "live/group_or_organization.rs"]
mod group_or_organization;

/// What belongs to a group, and a dataset's collaborators.
#[cfg(test)]
#[path = "live/members.rs"]
mod members;

/// Users and their API tokens.
#[cfg(test)]
#[path = "live/users.rs"]
mod users;

/// Who follows what.
#[cfg(test)]
#[path = "live/follows.rs"]
mod follows;

/// Tags and vocabularies, and translations of terms.
#[cfg(test)]
#[path = "live/tags.rs"]
mod tags;

/// A site's container, for things no call can do.
#[cfg(test)]
#[path = "live/container.rs"]
mod container;

/// Background jobs and task statuses.
#[cfg(test)]
#[path = "live/jobs.rs"]
mod jobs;

/// Files that a site stores.
#[cfg(test)]
#[path = "live/files.rs"]
mod files;

/// A site's settings, licenses and documentation.
#[cfg(test)]
#[path = "live/settings.rs"]
mod settings;

/// A dataset for the tables of one test.
#[cfg(test)]
#[path = "live/tables.rs"]
mod tables;

/// Tables: searching, paging, and SQL.
#[cfg(test)]
#[path = "live/datastore_search.rs"]
mod datastore_search;

/// Tables: writing, deleting and dumping.
#[cfg(test)]
#[path = "live/datastore.rs"]
mod datastore;

/// Loading files into tables.
#[cfg(test)]
#[path = "live/datapusher.rs"]
mod datapusher;

/// Activity streams.
#[cfg(test)]
#[path = "live/activities.rs"]
mod activities;
