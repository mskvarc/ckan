//! `activity_data_show`: a record as it was after an activity.

use crate::{
    http::operation::activities::activity,
    model::{ActivityObjectType, RawJson, RecordId},
};

operation! {
    /// Shows what CKAN keeps with an activity: the record as it was afterwards.
    ///
    /// Calls the `activity_data_show` action. You need to be allowed to see the activity. With an `object_type`, the
    /// result is the record alone, and [`RawJson::read`] turns it into a [`Dataset`](crate::model::Dataset) or whatever
    /// it is. Without one, the result is an object that has the record under its kind.
    ///
    /// ```
    /// use ckan::{http::operation::ActivityDataShow, model::ActivityObjectType};
    ///
    /// let show = ActivityDataShow::builder("4a02ff0e-4410-479a-9865-bfff65bbec34")
    ///     .object_type(ActivityObjectType::Dataset)
    ///     .build();
    /// # let _ = show;
    /// ```
    ActivityDataShow, ActivityDataShowBuilder: "activity_data_show" -> RawJson;
    start {
        /// The activity.
        id: RecordId,
    }
    optional {
        /// The kind of record. If the activity is about another kind, CKAN answers with a `NotFound` error.
        object_type: ActivityObjectType,
    }
    requirement |_call| activity();
}
