//! `package_collaborator_delete`: a user who's no longer a collaborator.

use crate::model::{DatasetRef, UserRef};

operation! {
    /// Takes a collaborator's role away.
    ///
    /// Calls the `package_collaborator_delete` action, which is open to admins of the dataset's organization. The site
    /// has to be configured for collaborators. If it isn't, it answers with a validation error. For a user who isn't a
    /// collaborator, you get a `NotFound` error.
    ///
    /// ```
    /// use ckan::http::operation::PackageCollaboratorDelete;
    ///
    /// let delete = PackageCollaboratorDelete::builder("air-quality-2025", "ada").build();
    /// # let _ = delete;
    /// ```
    PackageCollaboratorDelete, PackageCollaboratorDeleteBuilder: "package_collaborator_delete" -> ();
    start {
        /// The dataset.
        id: DatasetRef,
        /// The user.
        user_id: UserRef,
    }
}
