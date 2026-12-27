//! `activity_diff`: what an activity changed.

use crate::{
    http::operation::activities::activity,
    model::{ActivityObjectType, DiffType, RecordDiff, RecordId},
};

operation! {
    /// Shows what an activity changed, by comparing the record before and after it.
    ///
    /// Calls the `activity_diff` action. You need to be allowed to see the activity. For the first activity of a record
    /// CKAN answers with a `NotFound` error, because there's nothing before it.
    ///
    /// ```
    /// use ckan::{http::operation::ActivityDiff, model::ActivityObjectType};
    ///
    /// let diff = ActivityDiff::builder(
    ///     "4a02ff0e-4410-479a-9865-bfff65bbec34",
    ///     ActivityObjectType::Dataset,
    /// )
    /// .build();
    /// # let _ = diff;
    /// ```
    ActivityDiff, ActivityDiffBuilder: "activity_diff" -> RecordDiff;
    start {
        /// The activity.
        id: RecordId,
        /// The kind of record it's about.
        object_type: ActivityObjectType,
    }
    optional {
        /// How the differences are written, `Unified` by default.
        diff_type: DiffType,
    }
    requirement |_call| activity();
}
