//! `datastore_function_delete`: deleting a function.

use crate::{http::operation::datastore::datastore, model::FunctionName};

operation! {
    /// Deletes a function from the `DataStore` database.
    ///
    /// Calls the `datastore_function_delete` action, which only a sysadmin may use. CKAN only finds functions without
    /// arguments, and refuses to delete one that a table uses as a trigger.
    ///
    /// ```
    /// use ckan::http::operation::DatastoreFunctionDelete;
    ///
    /// let delete = DatastoreFunctionDelete::builder("trim_station").if_exists().build();
    /// # let _ = delete;
    /// ```
    DatastoreFunctionDelete, DatastoreFunctionDeleteBuilder: "datastore_function_delete" -> ();
    start {
        /// The function.
        name: FunctionName,
    }
    optional {
        /// Does nothing if there's no such function. By default that's an error.
        #[builder(with = || true)]
        if_exists: bool,
    }
    requirement |_call| datastore();
}
