//! `package_collaborator_list`: the collaborators of a dataset.

use crate::model::{Capacity, Collaborator, DatasetRef};

operation! {
    /// Lists the collaborators of a dataset.
    ///
    /// Calls the `package_collaborator_list` action, which is open to admins of the dataset's organization. The site
    /// has to be configured for collaborators. If it isn't, it answers with a validation error.
    ///
    /// ```
    /// use ckan::http::operation::PackageCollaboratorList;
    ///
    /// let list = PackageCollaboratorList::builder("air-quality-2025").build();
    /// # let _ = list;
    /// ```
    PackageCollaboratorList, PackageCollaboratorListBuilder: "package_collaborator_list" -> Vec<Collaborator>;
    start {
        /// The dataset.
        id: DatasetRef,
    }
    optional {
        /// Only collaborators with this role: [`Capacity::Editor`] or [`Capacity::Member`], and [`Capacity::Admin`] if
        /// the site allows it.
        capacity: Capacity,
    }
}
