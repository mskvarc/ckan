//! What the repository has on record for each supported release: the actions it has, and what it answered to each of
//! them.
//!
//! The action lists under `tests/surface/` are generated from CKAN's source, and the answers under `tests/fixtures/`
//! are recorded from a site that runs the release.

/// The supported releases.
#[cfg(test)]
#[path = "support/release.rs"]
mod release;

/// Reads the form that carries a call with a file.
#[cfg(test)]
#[path = "support/form.rs"]
mod form;

/// The action lists and the exclusions.
#[cfg(test)]
#[path = "surface/lists.rs"]
mod lists;

/// The typed operations, and the arguments each one can send.
#[cfg(test)]
#[path = "surface/operations.rs"]
mod operations;

/// The typed operations on groups, organizations and users.
#[cfg(test)]
#[path = "surface/people.rs"]
mod people;

/// The typed operations on tags, files, jobs and the site.
#[cfg(test)]
#[path = "surface/administration.rs"]
mod administration;

/// The typed operations for the plugins.
#[cfg(test)]
#[path = "surface/plugins.rs"]
mod plugins;

/// Compares the operations with the action lists.
#[cfg(test)]
#[path = "surface/coverage.rs"]
mod coverage;

/// The recorded answers.
#[cfg(test)]
#[path = "releases/recorded.rs"]
mod recorded;

/// The recorded answers, handed to the crate as if a site had sent them.
#[cfg(test)]
#[path = "releases/replay.rs"]
mod replay;

/// What the crate makes of every recorded answer, whatever the action: a result, a kind of error, or neither.
#[cfg(test)]
#[path = "releases/envelope.rs"]
mod envelope;

/// The operations: the request each one writes, and what it reads from each release's recorded answer.
#[cfg(test)]
#[path = "releases/calls.rs"]
mod calls;

/// An operation you define yourself.
#[cfg(test)]
#[path = "releases/plugin_action.rs"]
mod plugin_action;

/// What an older site makes of an argument, a value or an action that came with a later release.
#[cfg(test)]
#[path = "releases/differences.rs"]
mod differences;

/// What the bundled plugins' actions do besides what they're asked to do.
#[cfg(test)]
#[path = "releases/plugin_differences.rs"]
mod plugin_differences;
