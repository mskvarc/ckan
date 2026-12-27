//! Operations on background jobs and task statuses.

use crate::{
    operations::profile,
    recorded::Exchange,
    release::supported,
    replay::{assert_request, assert_whole, exchanges, read, replayed, sent},
};
use ckan::{
    http::{
        ActionErrorKind,
        ApiEndpoint,
        RequestError,
        ResponseError,
        SiteProfile,
        Unsupported,
        operation::{
            ArgumentName,
            CallPart,
            JobCancel,
            JobClear,
            JobClearAll,
            JobList,
            JobListIds,
            JobShow,
            Operation,
            TaskStatusDelete,
            TaskStatusShow,
            TaskStatusShowOfEntity,
            TaskStatusUpdate,
            TaskStatusUpdateMany,
        },
    },
    model::{QueueName, TaskStatusDraft},
};
use jiff::civil::date;

/// The exchange `name`, from the releases that have `ids_only` and `limit`.
fn of_2_12(name: &str) -> Exchange {
    exchanges(name).into_iter().find(|exchange| exchange.release == "2.12").unwrap()
}

#[test]
fn job_list_returns_the_jobs_that_wait() {
    for exchange in exchanges("job_list") {
        let jobs = replayed(&JobList::builder().queues(["default", "recorded"]).build(), &exchange);
        assert_whole(&jobs, exchange.response.success());
        let queues: Vec<_> = jobs.iter().map(|job| job.queue.as_str()).collect();
        assert_eq!(queues, ["default", "default", "recorded"]);
        assert_eq!(jobs[0].title.as_deref(), Some("A test job"));
    }
    for exchange in exchanges("job_list.after-clear") {
        assert_eq!(replayed(&JobList::builder().build(), &exchange), []);
    }
    let exchange = of_2_12("job_list.limit");
    assert_eq!(replayed(&JobList::builder().limit(1).build(), &exchange).len(), 1);
    let exchange = of_2_12("job_list.ids");
    let ids = replayed(&JobListIds::builder().build(), &exchange);
    assert_whole(&ids, exchange.response.success());
    assert_eq!(ids.len(), 3);
}

#[test]
fn a_limit_and_ids_alone_are_not_asked_of_a_site_that_is_older_or_not_known() {
    /// The part of the call that the site doesn't support.
    fn unsupported<O: Operation>(profile: SiteProfile, operation: &O) -> Option<CallPart> {
        let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).profile(profile);
        match endpoint.build().unwrap().request(operation) {
            Ok(_) => None,
            Err(RequestError::Unsupported(Unsupported::OlderRelease { part, .. } | Unsupported::UnknownRelease { part, .. })) => Some(part),
            Err(error) => panic!("{error:?}"),
        }
    }
    let (limited, ids) = (JobList::builder().limit(1).build(), JobListIds::builder().build());
    let argument = |name: &str| Some(CallPart::Argument(ArgumentName::from(name)));
    let known = supported().into_iter().map(|release| (release.name == "2.12", profile(&release)));
    for (is_new, profile) in known.chain([(false, SiteProfile::unknown())]) {
        assert_eq!(unsupported(profile.clone(), &limited), argument("limit").filter(|_| !is_new));
        assert_eq!(unsupported(profile.clone(), &ids), argument("ids_only").filter(|_| !is_new));
        assert_eq!(unsupported(profile, &JobList::builder().build()), None);
    }
}

#[test]
fn a_job_is_shown_and_cancelled_also_when_it_is_done() {
    for name in ["job_show", "job_show.done"] {
        for exchange in exchanges(name) {
            let id = sent(&exchange, "/body/id");
            let job = replayed(&JobShow::builder(id).build(), &exchange);
            assert_whole(&job, exchange.response.success());
            assert_eq!((job.id.as_str(), job.queue.as_str()), (id, "default"));
        }
    }
    for exchange in exchanges("job_list.done") {
        assert_eq!(replayed(&JobList::builder().queues(["default"]).build(), &exchange), []);
    }
    for name in ["job_cancel", "job_cancel.done"] {
        for exchange in exchanges(name) {
            replayed(&JobCancel::builder(sent(&exchange, "/body/id")).build(), &exchange);
        }
    }
}

#[test]
fn one_queue_or_every_queue_is_cleared() {
    // CKAN names a queue that doesn't exist, and touches no other.
    for (name, queue) in [("job_clear", "recorded"), ("job_clear.unknown-queue", "no-such-queue")] {
        for exchange in exchanges(name) {
            assert_eq!(replayed(&JobClear::builder(queue).build(), &exchange), [QueueName::from(queue)]);
        }
    }
    for exchange in exchanges("job_list.after-clear-of-unknown-queue") {
        assert_eq!(replayed(&JobList::builder().build(), &exchange).len(), 2);
    }
    for exchange in exchanges("job_clear.every-queue") {
        let queues = replayed(&JobClearAll::builder().build(), &exchange);
        assert!(queues.contains(&QueueName::from("default")), "{queues:?}");
    }
}

#[test]
fn a_call_that_clears_one_queue_always_names_it() {
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).build().unwrap();
    assert_eq!(endpoint.request(&JobClear::builder("").build()).unwrap().body(), r#"{"queues":[""]}"#);
    assert_eq!(endpoint.request(&JobClearAll::builder().build()).unwrap().body(), "{}");
}

/// The status `key` of the recorded task on the resource `entity`, with only its value set.
fn bare(entity: &str, key: &str, value: &str) -> TaskStatusDraft {
    TaskStatusDraft::builder()
        .entity_id(entity)
        .entity_type("resource")
        .task_type("recorded-task")
        .key(key)
        .value(value)
        .build()
}

/// The same, with a state, an error and a time.
fn whole(entity: &str, key: &str) -> TaskStatusDraft {
    TaskStatusDraft::builder()
        .entity_id(entity)
        .entity_type("resource")
        .task_type("recorded-task")
        .key(key)
        .value("1")
        .state("pending")
        .error("none")
        .last_updated(date(2025, 1, 1).at(0, 0, 0, 0))
        .build()
}

#[test]
fn a_task_status_is_written_shown_and_deleted() {
    for exchange in exchanges("task_status_update") {
        let draft = whole(sent(&exchange, "/body/entity_id"), "recorded");
        let status = replayed(&TaskStatusUpdate::builder(&draft).build(), &exchange);
        assert_whole(&status, exchange.response.success());
        assert_eq!((status.state.unwrap().as_str(), status.error.as_deref()), ("pending", Some("none")));
    }
    for exchange in exchanges("task_status_update_many") {
        let entity = sent(&exchange, "/body/data/0/entity_id");
        let update = TaskStatusUpdateMany::builder([whole(entity, "first"), whole(entity, "second")]).build();
        let updated = replayed(&update, &exchange);
        assert_whole(&updated, exchange.response.success());
        assert_eq!(updated.results.len(), 2);
    }
    for exchange in exchanges("task_status_show") {
        let status = replayed(&TaskStatusShow::builder(sent(&exchange, "/body/id")).build(), &exchange);
        assert_whole(&status, exchange.response.success());
    }
    for exchange in exchanges("task_status_show.entity") {
        let show = TaskStatusShowOfEntity::builder(sent(&exchange, "/body/entity_id"))
            .task_type("recorded-task")
            .key("first");
        assert_eq!(replayed(&show.build(), &exchange).key.as_str(), "first");
    }
    for exchange in exchanges("task_status_delete") {
        replayed(&TaskStatusDelete::builder(sent(&exchange, "/body/id")).build(), &exchange);
    }
}

#[test]
fn a_task_status_can_be_without_a_state_an_error_and_a_time() {
    for exchange in exchanges("task_status_update.value-alone") {
        let draft = bare(sent(&exchange, "/body/entity_id"), "alone", "1");
        let status = replayed(&TaskStatusUpdate::builder(&draft).build(), &exchange);
        assert_whole(&status, exchange.response.success());
        // For a new status, CKAN takes the time of the call.
        assert_eq!((status.state, status.error, status.last_updated.is_some()), (None, None, true));
    }
    for exchange in exchanges("task_status_show.old-database") {
        let status = replayed(&TaskStatusShow::builder(sent(&exchange, "/body/id")).build(), &exchange);
        assert_eq!(status.last_updated, None);
    }
}

#[test]
fn a_task_status_keeps_the_time_that_a_call_does_not_have() {
    for exchange in exchanges("task_status_update.without-time") {
        let draft = bare(sent(&exchange, "/body/entity_id"), "first", "2");
        let status = replayed(&TaskStatusUpdate::builder(&draft).build(), &exchange);
        assert_eq!((&*status.value, status.last_updated), ("2", Some(date(2025, 1, 1).at(0, 0, 0, 0))));
        assert_eq!((status.state.unwrap().as_str(), status.error.as_deref()), ("pending", Some("none")));
    }
}

#[test]
fn the_task_statuses_before_a_refused_one_are_saved() {
    for exchange in exchanges("task_status_update_many.refused") {
        let entity = sent(&exchange, "/body/data/0/entity_id");
        let update = TaskStatusUpdateMany::builder([bare(entity, "before", "1"), bare(entity, "", "1")]).build();
        assert_request(&update, &exchange);
        let Err(ResponseError::Action { error, .. }) = read(&update, &exchange) else {
            panic!("{} takes a status without a key", exchange.release);
        };
        assert!(matches!(error.kind, ActionErrorKind::Validation(_)));
    }
    for exchange in exchanges("task_status_show.after-refused") {
        let show = TaskStatusShowOfEntity::builder(sent(&exchange, "/body/entity_id"))
            .task_type("recorded-task")
            .key("before");
        assert_eq!(replayed(&show.build(), &exchange).value, "1");
    }
}
