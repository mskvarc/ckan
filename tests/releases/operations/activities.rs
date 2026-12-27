//! Operations on activity streams.

use crate::{
    operations::profile,
    recorded::Exchange,
    release::supported,
    replay::{Replay, assert_request, assert_whole, assert_whole_but_for_nulls, exchanges, read, replayed, sent},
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
            ActivityCreate,
            ActivityDataShow,
            ActivityDelete,
            ActivityDeleteAll,
            ActivityDeleteAllButLatest,
            ActivityDeleteBetween,
            ActivityDeleteCounts,
            ActivityDeleteOlderThan,
            ActivityDiff,
            ActivityShow,
            ArgumentName,
            CallPart,
            DashboardActivityList,
            DashboardMarkActivitiesOld,
            DashboardNewActivitiesCount,
            GroupActivityList,
            Operation,
            OrganizationActivityList,
            PackageActivityList,
            RecentlyChangedPackagesActivityList,
            SendEmailNotifications,
            UserActivityList,
        },
    },
    model::{Activity, ActivityObjectType, ActivityTime, Dataset, DiffType, OtherFields, PermissionLabel},
};
use jiff::{SignedDuration, civil::date};
use serde_json::{Value, json};
use std::num::NonZeroU32;

/// The kinds of activity.
fn kinds(activities: &[Activity]) -> Vec<&str> {
    activities.iter().map(|activity| activity.activity_type.as_ref().unwrap().as_str()).collect()
}

/// The dataset, user or activity that a recorded call names.
fn id(exchange: &Exchange) -> &str {
    sent(exchange, "/body/id")
}

/// The recorded time of a limit, in seconds since 1970.
fn limit(exchange: &Exchange, name: &str) -> ActivityTime {
    let seconds = exchange.request["body"][name].as_f64().unwrap();
    let start = date(1970, 1, 1).at(0, 0, 0, 0);
    ActivityTime::from(start.checked_add(SignedDuration::from_secs_f64(seconds)).unwrap())
}

#[test]
fn the_activities_of_a_dataset_are_listed_and_narrowed() {
    for exchange in exchanges("package_activity_list") {
        let activities = replayed(&PackageActivityList::builder(id(&exchange)).build(), &exchange);
        assert_whole_but_for_nulls(&activities, exchange.response.success());
        assert_eq!(kinds(&activities), ["changed package", "changed package", "new package"]);
        assert_eq!(activities[0].permission_labels.is_some(), exchange.release != "2.10");
        assert_eq!(activities[0].is_new, None);
    }
    for exchange in exchanges("package_activity_list.narrowed") {
        let list = PackageActivityList::builder(id(&exchange))
            .limit(1)
            .offset(0)
            .include_hidden_activity()
            .activity_types(["changed package"]);
        assert_eq!(kinds(&replayed(&list.build(), &exchange)), ["changed package"]);
    }
    for exchange in exchanges("package_activity_list.excluded-types") {
        let list = PackageActivityList::builder(id(&exchange)).exclude_activity_types(["new package"]);
        assert_eq!(kinds(&replayed(&list.build(), &exchange)), ["changed package"; 2]);
    }
}

#[test]
fn a_list_ends_before_or_starts_after_a_time() {
    for exchange in exchanges("package_activity_list.before") {
        let list = PackageActivityList::builder(id(&exchange)).before(limit(&exchange, "before")).limit(1);
        assert_eq!(kinds(&replayed(&list.build(), &exchange)), ["changed package"]);
    }
    for exchange in exchanges("package_activity_list.after") {
        let list = PackageActivityList::builder(id(&exchange)).after(limit(&exchange, "after")).limit(1);
        assert_eq!(kinds(&replayed(&list.build(), &exchange)), ["changed package"]);
    }
}

#[test]
fn the_activities_of_other_records_are_listed() {
    for exchange in exchanges("user_activity_list") {
        let activities = replayed(&UserActivityList::builder("org-editor").limit(3).build(), &exchange);
        assert_whole_but_for_nulls(&activities, exchange.response.success());
        assert_eq!(activities.len(), 3);
    }
    for exchange in exchanges("group_activity_list") {
        let activities = replayed(&GroupActivityList::builder("seeded-group").limit(3).build(), &exchange);
        assert_whole_but_for_nulls(&activities, exchange.response.success());
    }
    for exchange in exchanges("organization_activity_list") {
        let list = OrganizationActivityList::builder("seeded-organization").limit(3);
        assert_whole_but_for_nulls(&replayed(&list.build(), &exchange), exchange.response.success());
    }
    for exchange in exchanges("recently_changed_packages_activity_list") {
        let list = RecentlyChangedPackagesActivityList::builder().limit(2).offset(0);
        let activities = replayed(&list.build(), &exchange);
        assert_whole_but_for_nulls(&activities, exchange.response.success());
        assert_eq!(activities.len(), 2);
    }
}

#[test]
fn a_dashboard_says_what_is_new() {
    for exchange in exchanges("dashboard_activity_list") {
        let activities = replayed(&DashboardActivityList::builder().limit(3).offset(0).build(), &exchange);
        assert_whole_but_for_nulls(&activities, exchange.response.success());
        assert!(activities.iter().all(|activity| activity.is_new.is_some()));
    }
    for exchange in exchanges("dashboard_new_activities_count") {
        assert_eq!(replayed(&DashboardNewActivitiesCount::builder().build(), &exchange), 4);
    }
    for exchange in exchanges("dashboard_mark_activities_old") {
        replayed(&DashboardMarkActivitiesOld::builder().build(), &exchange);
    }
    for exchange in exchanges("send_email_notifications") {
        replayed(&SendEmailNotifications::builder().build(), &exchange);
    }
}

#[test]
fn an_activity_has_the_dataset_as_it_was() {
    for exchange in exchanges("activity_show") {
        let activity = replayed(&ActivityShow::builder(id(&exchange)).build(), &exchange);
        assert_whole_but_for_nulls(&activity, exchange.response.success());
        assert!(activity.timestamp.is_some());
    }
    for exchange in exchanges("activity_data_show") {
        let show = ActivityDataShow::builder(id(&exchange)).object_type(ActivityObjectType::Dataset);
        let data = replayed(&show.build(), &exchange);
        assert_whole(&data, exchange.response.success());
        assert_eq!(data.read::<Dataset>().unwrap().title.as_deref(), Some("Later"));
    }
    for exchange in exchanges("activity_data_show.whole") {
        let data = replayed(&ActivityDataShow::builder(id(&exchange)).build(), &exchange);
        assert_eq!(data.read::<Value>().unwrap()["package"]["title"], "Later");
    }
}

#[test]
fn an_activity_shows_what_it_changed_in_three_formats() {
    for (name, format, part) in [
        ("activity_diff", DiffType::Unified, "+  \"title\": \"Later\""),
        ("activity_diff.context", DiffType::Context, "!   \"title\": \"Later\""),
        ("activity_diff.html", DiffType::Html, "<table"),
    ] {
        for exchange in exchanges(name) {
            let diff = ActivityDiff::builder(id(&exchange), ActivityObjectType::Dataset).diff_type(format);
            let diff = replayed(&diff.build(), &exchange);
            assert_whole_but_for_nulls(&diff, exchange.response.success());
            assert!(diff.diff.contains(part), "{}", diff.diff);
            assert_eq!(diff.activities.len(), 2);
        }
    }
}

/// The recorded call that creates an activity. You can add `labels` to it.
fn invented(exchange: &Exchange, labels: Option<[&str; 1]>) -> ActivityCreate {
    let package = json!({ "title": "Invented" });
    ActivityCreate::builder()
        .user_id(sent(exchange, "/body/user_id"))
        .object_id(sent(exchange, "/body/object_id"))
        .activity_type("changed package")
        .data(OtherFields::try_new(&json!({ "package": package })).unwrap())
        .maybe_permission_labels(labels)
        .build()
}

#[test]
fn an_activity_is_created_unless_the_site_keeps_none() {
    for exchange in exchanges("activity_create") {
        let created = replayed(&invented(&exchange, None), &exchange).unwrap();
        assert_whole_but_for_nulls(&created, exchange.response.success());
    }
    for exchange in exchanges("activity_create.turned-off") {
        assert_eq!(replayed(&invented(&exchange, None), &exchange), None);
    }
    for exchange in exchanges("activity_create.permission-labels") {
        let create = invented(&exchange, Some(["public"]));
        let release = supported().into_iter().find(|release| release.name == exchange.release).unwrap();
        for profile in [profile(&release), SiteProfile::unknown()] {
            let is_new = profile.version().is_some() && exchange.release != "2.10";
            assert_eq!(profile.check(&create.requirement()).is_ok(), is_new);
        }
        if exchange.release != "2.10" {
            let created = replayed(&create, &exchange).unwrap();
            assert_eq!(created.permission_labels, Some(vec![PermissionLabel::from("public")]));
        }
    }
}

#[test]
fn activities_are_deleted_by_the_call_that_says_which() {
    let count = |count: u32| NonZeroU32::new(count).unwrap();
    for exchange in exchanges("activity_delete") {
        replayed(&ActivityDelete::builder(id(&exchange)).build(), &exchange);
    }
    let january = || ActivityDeleteBetween::builder(date(2001, 1, 1).at(0, 0, 0, 0), date(2001, 2, 1).at(0, 0, 0, 0));
    // One activity was dated back into the range, and another one was made older than a day.
    let one = json!({ "message": "Deleted 1 rows from the activity table." });
    for exchange in exchanges("activity_delete.range") {
        replayed(&january().batch_size(100).build(), &exchange);
        assert_eq!(*exchange.response.success(), one);
    }
    for exchange in exchanges("activity_delete.offset") {
        replayed(&ActivityDeleteOlderThan::builder(count(1)).build(), &exchange);
        assert_eq!(*exchange.response.success(), one);
    }
    for exchange in exchanges("activity_delete.keep") {
        replayed(&ActivityDeleteAllButLatest::builder(count(1)).build(), &exchange);
    }
    for exchange in exchanges("activity_delete_all") {
        replayed(&ActivityDeleteAll::builder().batch_size(100).build(), &exchange);
    }
    for exchange in exchanges("activity_delete_counts") {
        let counts = replayed(&ActivityDeleteCounts::builder().build(), &exchange);
        assert_whole(&counts, exchange.response.success());
        assert!(counts.total > 100);
    }
}

#[test]
fn a_range_and_a_number_to_keep_are_never_in_one_call() {
    // With both, 2.12.2 deletes activities outside the range, as the recorded lists before and after show.
    let lists = ["before", "after"].map(|when| {
        let exchange = exchanges(&format!("package_activity_list.{when}-range-with-keep")).remove(0);
        let list = PackageActivityList::builder(id(&exchange)).activity_types(["changed package"]).build();
        replayed(&list, &exchange).len()
    });
    assert_eq!(lists, [4, 1]);
    let sent = |operation: &ActivityDeleteAllButLatest| {
        let profile = profile(&supported().pop().unwrap());
        let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).profile(profile);
        serde_json::from_slice::<Value>(endpoint.build().unwrap().request(operation).unwrap().body()).unwrap()
    };
    assert_eq!(
        sent(&ActivityDeleteAllButLatest::builder(NonZeroU32::MIN).build()),
        json!({ "keep": 1, "start_date": "1970-01-01T00:00:00", "end_date": "9999-12-31T00:00:00" })
    );
}

#[test]
fn an_activity_of_an_old_database_is_read() {
    for exchange in exchanges("package_activity_list.old-database") {
        let activities = replayed(&PackageActivityList::builder(id(&exchange)).build(), &exchange);
        // 2.12 leaves out an activity that has no user.
        assert_eq!(activities.len(), usize::from(exchange.release != "2.12"));
    }
    for exchange in exchanges("activity_show.old-database") {
        let activity = replayed(&ActivityShow::builder(id(&exchange)).build(), &exchange);
        assert_whole_but_for_nulls(&activity, exchange.response.success());
        assert_eq!((activity.timestamp, activity.user_id, activity.object_id), (None, None, None));
        assert_eq!((activity.activity_type, activity.data.to_string()), (None, "{}".to_owned()));
    }
}

#[tokio::test]
async fn a_walk_through_activities_ends_with_an_empty_page() {
    // Every page gets the same recorded answer, so the walk goes on, each time after what was returned.
    let exchange = exchanges("package_activity_list").remove(0);
    let (client, replay) = Replay::client(&exchange);
    let mut pages = client.activities().package_list("a").limit(3).offset(2).pages();
    for _ in 0..3 {
        pages.next().await.unwrap().unwrap();
    }
    let offsets = replay.requests().into_iter().map(|request| {
        let body: Value = serde_json::from_slice(request.body()).unwrap();
        (body["offset"].as_u64().unwrap(), body["limit"].as_u64().unwrap())
    });
    assert_eq!(offsets.collect::<Vec<_>>(), [(2, 3), (5, 3), (8, 3)]);

    let mut empty = exchanges("package_activity_list").remove(0);
    empty.response.body["result"] = json!([]);
    let (client, replay) = Replay::client(&empty);
    assert_eq!(client.activities().dashboard_list().pages().try_collect().await.unwrap(), []);
    assert_eq!(replay.requests().len(), 1);
}

#[test]
fn a_date_and_time_is_refused_as_a_limit() {
    for exchange in exchanges("package_activity_list.iso-timestamp") {
        let list = PackageActivityList::builder(id(&exchange)).build();
        let Err(ResponseError::Action { error, .. }) = read(&list, &exchange) else {
            panic!("{} takes the time it returns", exchange.release);
        };
        assert!(matches!(error.kind, ActionErrorKind::Validation(_)));
    }
}

#[test]
fn labels_are_not_sent_to_a_site_that_ignores_them() {
    let exchange = exchanges("activity_create.permission-labels").remove(0);
    let create = invented(&exchange, Some(["public"]));
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).build().unwrap();
    let Err(RequestError::Unsupported(Unsupported::UnknownRelease { part, .. })) = endpoint.request(&create) else {
        panic!("the labels are sent to a site of unknown release");
    };
    assert_eq!(part, CallPart::Argument(ArgumentName::from("permission_labels")));
    assert_request(&invented(&exchange, None), &exchanges("activity_create").remove(0));
}
