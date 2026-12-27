//! What an operation is.

use crate::{
    http::{
        SiteProfile,
        operation::{ActionName, Arguments, ArgumentsError, Requirement},
    },
    model::{RawJson, ShapeError},
};

/// A call to one action: its name, its arguments, what it needs from the site, and how to read its result.
///
/// The crate has an operation for every action CKAN ships with. The trait is open, so you can implement it for an
/// action of any other plugin and send that with [`Client::send`](crate::client::Client::send), the way the crate sends
/// its own:
///
/// ```
/// use ckan::{
///     http::{
///         SiteProfile,
///         operation::{
///             ActionName,
///             Arguments,
///             ArgumentsError,
///             Operation,
///             Requirement,
///             SiteReaction,
///         },
///     },
///     model::{RawJson, ShapeError},
/// };
/// use serde::{Deserialize, Serialize};
///
/// /// The `harvest_source_list` action of the `harvest` plugin.
/// #[derive(Serialize)]
/// struct HarvestSourceList {
///     only_mine: bool,
/// }
///
/// #[derive(Deserialize)]
/// struct HarvestSource {
///     id: String,
///     url: String,
/// }
///
/// impl Operation for HarvestSourceList {
///     type Output = Vec<HarvestSource>;
///
///     fn action(&self) -> ActionName {
///         ActionName::from_static("harvest_source_list")
///     }
///
///     fn arguments(&self, _: &SiteProfile) -> Result<Arguments, ArgumentsError> {
///         Arguments::try_new(self)
///     }
///
///     fn requirement(&self) -> Requirement {
///         Requirement::plugin("harvest", SiteReaction::Refuses)
///     }
///
///     fn read(&self, result: RawJson) -> Result<Vec<HarvestSource>, ShapeError> {
///         result.read()
///     }
/// }
/// ```
///
/// Any method added to the trait later will have a default, so your implementation keeps compiling.
pub trait Operation {
    /// What a successful call returns.
    type Output;

    /// The name of the action.
    fn action(&self) -> ActionName;

    /// The arguments, the way `site` takes them. They're the same for every site, unless a release renamed one.
    ///
    /// # Errors
    ///
    /// Returns [`ArgumentsError`] when they can't be written as a JSON object.
    fn arguments(&self, site: &SiteProfile) -> Result<Arguments, ArgumentsError>;

    /// What the call needs from the site, given the arguments that are set. By default it needs nothing.
    ///
    /// This decides which sites the call is sent to, so if an older site misreads an argument, you have to name that
    /// argument here.
    fn requirement(&self) -> Requirement {
        Requirement::any()
    }

    /// Reads the `result` of a successful call. Go by its shape: a release that leaves out a member or adds one is no
    /// reason to fail.
    ///
    /// # Errors
    ///
    /// Returns [`ShapeError`] when the result isn't what the action returns.
    fn read(&self, result: RawJson) -> Result<Self::Output, ShapeError>;
}
