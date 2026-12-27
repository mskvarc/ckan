//! `datastore_function_create`: a function that a trigger calls.

use crate::{
    http::operation::{Requirement, SiteReaction, datastore::datastore},
    model::{ArgumentMode, CkanVersion, FunctionArgument, FunctionName, List, TypeName},
    query::Sql,
};

operation! {
    /// Creates a function in the `DataStore` database, for a table to use as a trigger.
    ///
    /// Calls the `datastore_function_create` action, which only a sysadmin may use. A function for a trigger takes no
    /// arguments and returns `trigger`.
    ///
    /// ```
    /// use ckan::http::operation::DatastoreFunctionCreate;
    ///
    /// let trim = DatastoreFunctionCreate::builder(
    ///     "trim_station",
    ///     "BEGIN NEW.station := trim(NEW.station); RETURN NEW; END;",
    /// )
    /// .rettype("trigger")
    /// .or_replace()
    /// .build();
    /// # let _ = trim;
    /// ```
    DatastoreFunctionCreate, DatastoreFunctionCreateBuilder: "datastore_function_create" -> ();
    start {
        /// The name.
        name: FunctionName,
        /// What the function does: a block of PL/pgSQL, from `BEGIN` to `END;`.
        definition: Sql,
    }
    optional {
        /// The arguments. An output argument needs CKAN 2.12: an older site silently turns it into an input argument.
        /// No action deletes a function that has arguments.
        #[builder(into)]
        arguments: List<FunctionArgument>,
        /// What the function returns, which is nothing by default.
        #[builder(into)]
        rettype: TypeName,
        /// Replaces a function that has the same name and arguments. CKAN refuses that by default.
        #[builder(with = || true)]
        or_replace: bool,
    }
    requirement |call| datastore().and(coming_out(call.arguments.as_ref()));
}

/// What arguments need if they aren't only for input.
fn coming_out(arguments: Option<&List<FunctionArgument>>) -> Option<Requirement> {
    let is_out = |argument: &FunctionArgument| argument.mode() != ArgumentMode::In;
    let needed = || Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads);
    arguments?.as_slice().iter().any(is_out).then(|| needed().of_argument("arguments"))
}
