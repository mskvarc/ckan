//! `package_collaborator_list_for_user`: the datasets a user collaborates on.

use crate::model::{Capacity, Collaboration, UserRef};

operation! {
    /// Lists the datasets a user is a collaborator of.
    ///
    /// Calls the `package_collaborator_list_for_user` action, which is open to that user and to sysadmins. The site has
    /// to be configured for collaborators. If it isn't, it answers with a validation error.
    ///
    /// ```
    /// use ckan::http::operation::PackageCollaboratorListForUser;
    ///
    /// let list = PackageCollaboratorListForUser::builder("ada").build();
    /// # let _ = list;
    /// ```
    PackageCollaboratorListForUser, PackageCollaboratorListForUserBuilder: "package_collaborator_list_for_user" -> Vec<Collaboration>;
    start {
        /// The user.
        id: UserRef,
    }
    optional {
        /// Only datasets where the user has this role: [`Capacity::Editor`] or [`Capacity::Member`], and
        /// [`Capacity::Admin`] if the site allows it.
        capacity: Capacity,
    }
}
