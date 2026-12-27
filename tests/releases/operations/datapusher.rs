//! The operations of the `DataPusher`.

use crate::replay::{assert_request, assert_whole_but_for_nulls, exchanges, read, replayed, sent};
use ckan::{
    http::{
        ActionErrorKind,
        ResponseError,
        operation::{DatapusherStatus, DatapusherSubmit},
    },
    model::TaskState,
};
use serde_json::Value;

#[test]
fn a_file_is_submitted_and_the_answer_says_whether_a_job_was_started() {
    // The recorded call also spells out what CKAN does by default, but the crate only sends what turns something on.
    for exchange in exchanges("datapusher_submit") {
        let submit = DatapusherSubmit::builder(sent(&exchange, "/body/resource_id")).ignore_hash().build();
        assert!(replayed(&submit, &exchange));
    }
    for exchange in exchanges("datapusher_submit.unknown-resource") {
        assert!(!replayed(&DatapusherSubmit::builder("no-such-resource").build(), &exchange));
    }
}

#[test]
fn the_state_of_a_job_is_shown_and_its_key_is_not() {
    for exchange in exchanges("datapusher_status") {
        let job = replayed(&DatapusherStatus::builder(sent(&exchange, "/body/resource_id")).build(), &exchange);
        assert_whole_but_for_nulls(&job, exchange.response.success());
        assert_eq!(job.status, Some(TaskState::from("complete")));
        assert_eq!(job.error.as_ref().unwrap().to_string(), "{}");
        let info: Value = job.task_info.clone().unwrap().read().unwrap();
        assert_eq!(info["status"], "complete");
        assert_eq!(job.job_key.as_ref().unwrap().expose(), "[redacted]");
        assert!(format!("{job:?}").contains("job_key: Some(JobKey([redacted]))"), "{job:?}");
    }
    for exchange in exchanges("datapusher_status.never-submitted") {
        let status = DatapusherStatus::builder(sent(&exchange, "/body/resource_id")).build();
        assert_request(&status, &exchange);
        let Err(ResponseError::Action { error, .. }) = read(&status, &exchange) else {
            panic!("{} knows a job that nobody started", exchange.release);
        };
        assert_eq!(error.kind, ActionErrorKind::NotFound);
    }
}
