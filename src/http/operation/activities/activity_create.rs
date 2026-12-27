//! `activity_create`: an activity of your own.

use crate::{
    http::operation::activities::activity,
    model::{Activity, ActivityType, List, OtherFields, PermissionLabel, RecordId, UserRef},
};

operation! {
    /// Creates an activity for something that CKAN doesn't see.
    ///
    /// Calls the `activity_create` action, which only a sysadmin may use. CKAN writes the usual activities by itself.
    /// The result is `None` when the site has its activity streams turned off.
    ///
    /// ```
    /// use ckan::{http::operation::ActivityCreate, model::OtherFields};
    ///
    /// let create = ActivityCreate::builder()
    ///     .user_id("ada")
    ///     .object_id("1dd1ce0f-0f2f-4b0c-b3ba-b2d1d5b1c8e4")
    ///     .activity_type("changed package")
    ///     .data(OtherFields::default().with("source", "nightly import"))
    ///     .build();
    /// # let _ = create;
    /// ```
    ActivityCreate, ActivityCreateBuilder: "activity_create" -> Option<Activity>;
    required {
        /// The user who did it.
        #[builder(into)]
        user_id: UserRef,
        /// The record it was done to, by its id. CKAN doesn't find it by name.
        #[builder(into)]
        object_id: RecordId,
        /// What was done. CKAN refuses a type it doesn't know.
        #[builder(into)]
        activity_type: ActivityType,
    }
    optional {
        /// What to keep with the activity. `activity_data_show` and `activity_diff` look for the record under the name
        /// of its kind, such as `package`.
        data: OtherFields,
        /// Who may see the activity: anyone with one of these labels. Needs CKAN 2.11: an older site silently ignores
        /// it. Without labels, only a sysadmin sees the activity of a dataset.
        #[since(2, 11, Misreads)]
        #[builder(into)]
        permission_labels: List<PermissionLabel>,
    }
    requirement |_call| activity();
}
