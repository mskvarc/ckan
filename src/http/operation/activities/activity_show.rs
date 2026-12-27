//! `activity_show`: one activity.

use crate::{
    http::operation::activities::activity,
    model::{Activity, RecordId},
};

operation! {
    /// Shows an activity.
    ///
    /// Calls the `activity_show` action. You need to be allowed to see the dataset the activity is about. An activity
    /// about anything else is for sysadmins only.
    ///
    /// ```
    /// use ckan::http::operation::ActivityShow;
    ///
    /// let show = ActivityShow::builder("4a02ff0e-4410-479a-9865-bfff65bbec34").build();
    /// # let _ = show;
    /// ```
    ActivityShow, ActivityShowBuilder: "activity_show" -> Activity;
    start {
        /// The activity.
        id: RecordId,
    }
    requirement |_call| activity();
}
