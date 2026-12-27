//! `package_collaborator_create`: a collaborator of a dataset.

use crate::model::{Capacity, Collaborator, DatasetRef, UserRef};

operation! {
    /// Makes a user a collaborator of a dataset, or gives a collaborator another role.
    ///
    /// Calls the `package_collaborator_create` action, which is open to admins of the dataset's organization. The site
    /// has to be configured for collaborators. If it isn't, it answers with a validation error.
    ///
    /// ```
    /// use ckan::{http::operation::PackageCollaboratorCreate, model::Capacity};
    ///
    /// let create = PackageCollaboratorCreate::builder("air-quality-2025", "ada")
    ///     .capacity(Capacity::Editor)
    ///     .build();
    /// # let _ = create;
    /// ```
    PackageCollaboratorCreate, PackageCollaboratorCreateBuilder: "package_collaborator_create" -> Collaborator;
    start {
        /// The dataset.
        id: DatasetRef,
        /// The user.
        user_id: UserRef,
    }
    required {
        /// The role: [`Capacity::Editor`] or [`Capacity::Member`], and [`Capacity::Admin`] if the site allows it.
        capacity: Capacity,
    }
}
