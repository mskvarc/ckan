//! `bulk_update_delete`: deleting several datasets in one call.

use crate::model::{List, RecordId};

operation! {
    /// Deletes several datasets of an organization, the way `package_delete` deletes one.
    ///
    /// Calls the `bulk_update_delete` action. You need to be an admin of the organization.
    ///
    /// Name the datasets and the organization by their ids. If a dataset is named any other way, or belongs to another
    /// organization, CKAN silently skips it.
    ///
    /// CKAN 2.12.2 fails with an `Internal` error, and changes nothing, when one of the datasets has a relationship
    /// that isn't in its search index.
    ///
    /// ```
    /// use ckan::http::operation::BulkUpdateDelete;
    ///
    /// let update = BulkUpdateDelete::builder("0b1c")
    ///     .datasets(["a1b2", "c3d4"])
    ///     .build();
    /// # let _ = update;
    /// ```
    BulkUpdateDelete, BulkUpdateDeleteBuilder: "bulk_update_delete" -> ();
    start {
        /// The organization, by its id, not its name.
        org_id: RecordId,
    }
    required {
        /// The datasets, by their ids, not their names.
        #[builder(into)]
        datasets: List<RecordId>,
    }
}
