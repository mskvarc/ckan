//! Background jobs and task statuses, on every test site.

use crate::{
    container::{do_jobs, put_jobs},
    site::{admin, sites, unused_name},
};
use ckan::{
    client::ClientError,
    http::{ActionErrorKind, Unsupported},
    model::{Job, QueueName, TaskStatusDraft},
};
use jiff::civil::date;

// This is a single test because it clears every queue of the site, even those of another test.
#[tokio::test]
#[ignore = "needs the test sites"]
async fn jobs_are_listed_shown_cancelled_and_cleared() {
    for site in sites() {
        let client = admin(&site).await;
        let jobs = client.jobs();
        let (first, second) = (unused_name("first"), unused_name("second"));
        put_jobs(&site, &[&first, &first, &first, &second]);
        let waiting = async |queue: &str| -> Vec<Job> { jobs.list().queues([queue]).send().await.unwrap() };

        let listed = waiting(&first).await;
        assert_eq!(
            (listed.len(), listed[0].queue.as_str(), listed[0].title.as_deref()),
            (3, &*first, Some("A test job"))
        );
        assert_eq!(jobs.list().queues([&*first, &*second]).send().await.unwrap().len(), 4);
        assert!(jobs.list().send().await.unwrap().len() >= 4);
        let none: [&str; 0] = [];
        assert!(jobs.list().queues(none).send().await.unwrap().len() >= 4, "no queue is no condition");
        assert_eq!(waiting("no-such-queue").await, []);
        let shown = jobs.show(&listed[0].id).send().await.unwrap();
        assert_eq!(shown, listed[0]);

        let limited = jobs.list().queues([&*first]).limit(2).send().await;
        let ids = jobs.list_ids().queues([&*first, &*second]).limit(3).send().await;
        if site.release.name == "2.12" {
            assert_eq!(limited.unwrap(), listed[..2]);
            let of_first: Vec<_> = listed.iter().map(|job| job.id.clone()).collect();
            assert_eq!(ids.unwrap(), of_first);
            assert_eq!(jobs.list_ids().queues([&*first]).send().await.unwrap(), of_first);
        } else {
            // An older site would return everything, so the client doesn't send it the call.
            assert!(matches!(limited, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
            assert!(matches!(ids, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        }

        jobs.cancel(&listed[0].id).send().await.unwrap();
        assert_eq!(waiting(&first).await, listed[1..]);
        let again = jobs.cancel(&listed[0].id).send().await.unwrap_err();
        assert_eq!(again.kind(), Some(&ActionErrorKind::NotFound));

        // The site still knows a job that's done, and cancels it without an error.
        let done = waiting(&second).await.remove(0);
        do_jobs(&site, &second);
        assert_eq!(waiting(&second).await, []);
        assert_eq!(jobs.show(&done.id).send().await.unwrap(), done);
        jobs.cancel(&done.id).send().await.unwrap();

        // CKAN names a queue that doesn't exist, and clears nothing.
        assert_eq!(jobs.clear("no-such-queue").send().await.unwrap(), [QueueName::from("no-such-queue")]);
        put_jobs(&site, &[&second]);
        assert_eq!((waiting(&first).await.len(), waiting(&second).await.len()), (2, 1));
        assert_eq!(jobs.clear(&*first).send().await.unwrap(), [QueueName::from(&*first)]);
        assert_eq!((waiting(&first).await.len(), waiting(&second).await.len()), (0, 1));
        put_jobs(&site, &[&first]);
        let cleared = jobs.clear_all().send().await.unwrap();
        assert!([&first, &second].iter().all(|queue| cleared.contains(&QueueName::from(queue.as_str()))));
        // Another test may have put a job into another queue since then.
        assert_eq!(jobs.list().queues([&*first, &*second]).send().await.unwrap(), []);

        let refused = site.client("org-admin").jobs().clear_all().send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));

        // Without a limit, 2.12 silently leaves out jobs.
        put_jobs(&site, &vec![&*first; 205]);
        assert_eq!(waiting(&first).await.len(), if site.release.name == "2.12" { 200 } else { 205 });
        if site.release.name == "2.12" {
            assert_eq!(jobs.list().queues([&*first]).limit(1000).send().await.unwrap().len(), 205);
        }
        jobs.clear(&*first).send().await.unwrap();
    }
}

/// The status of a task on a resource, with only its value set.
fn draft(entity: &str, key: &str, value: &str) -> TaskStatusDraft {
    TaskStatusDraft::builder()
        .entity_id(entity)
        .entity_type("resource")
        .task_type("link-check")
        .key(key)
        .value(value)
        .build()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_task_status_is_written_changed_and_deleted() {
    let time = date(2025, 1, 2).at(3, 4, 5, 0);
    for site in sites() {
        let client = admin(&site).await;
        let statuses = client.task_statuses();
        let entity = unused_name("entity");
        let whole = TaskStatusDraft::builder()
            .entity_id(&*entity)
            .entity_type("resource")
            .task_type("link-check")
            .key("nightly")
            .value("404")
            .state("error")
            .error("not found")
            .last_updated(time)
            .build();
        let created = statuses.update(&whole).send().await.unwrap();
        assert_eq!((&*created.value, created.last_updated), ("404", Some(time)));

        // CKAN keeps whatever the next call leaves out, even the time.
        let changed = statuses.update(&draft(&entity, "nightly", "200")).send().await.unwrap();
        assert_eq!((&changed.id, &*changed.value), (&created.id, "200"));
        assert_eq!((changed.state.unwrap().as_str(), changed.error.as_deref()), ("error", Some("not found")));
        assert_eq!(changed.last_updated, Some(time));

        // Anyone can read it.
        let everyone = site.anonymous();
        let shown = everyone.task_statuses().show(&created.id).send().await.unwrap();
        let found = everyone.task_statuses().show_of_entity(&*entity).task_type("link-check").key("nightly");
        assert_eq!(found.send().await.unwrap(), shown);

        // If you give its id, you can change a status's key.
        let moved = TaskStatusDraft::builder()
            .id(&created.id)
            .entity_id(&*entity)
            .entity_type("resource")
            .task_type("link-check")
            .key("weekly")
            .value("200")
            .build();
        assert_eq!(statuses.update(&moved).send().await.unwrap().id, created.id);
        let old = statuses.show_of_entity(&*entity).task_type("link-check").key("nightly").send().await;
        assert_eq!(old.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));

        statuses.delete(&created.id).send().await.unwrap();
        let gone = statuses.show(&created.id).send().await.unwrap_err();
        assert_eq!(gone.kind(), Some(&ActionErrorKind::NotFound));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn several_task_statuses_are_written_up_to_the_first_that_is_refused() {
    for site in sites() {
        let client = admin(&site).await;
        let statuses = client.task_statuses();
        let entity = unused_name("entity");
        let written = statuses.update_many([draft(&entity, "a", "1"), draft(&entity, "b", "2")]).send().await.unwrap();
        let values: Vec<_> = written.results.iter().map(|status| &*status.value).collect();
        assert_eq!(values, ["1", "2"]);

        let several = [draft(&entity, "c", "3"), draft(&entity, "", "4"), draft(&entity, "e", "5")];
        let refused = statuses.update_many(several).send().await.unwrap_err();
        assert!(matches!(refused.kind(), Some(ActionErrorKind::Validation(_))));
        let of_key = async |key: &str| statuses.show_of_entity(&*entity).task_type("link-check").key(key).send().await;
        let saved = of_key("c").await.unwrap();
        assert_eq!(saved.value, "3");
        assert!(of_key("e").await.is_err());

        for id in written.results.into_iter().map(|status| status.id).chain([saved.id]) {
            statuses.delete(id).send().await.unwrap();
        }
    }
}
