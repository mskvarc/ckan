//! Activity streams, on every test site.

use crate::{
    people::newcomer,
    site::{Site, admin, sites, unused_name},
};
use ckan::{
    client::{Client, ClientError, ReqwestTransport},
    http::{ActionErrorKind, Unsupported},
    model::{
        Activity,
        ActivityObjectType,
        Dataset,
        DatasetChanges,
        DatasetDraft,
        DiffType,
        GroupDraft,
        OrganizationChanges,
        OrganizationDraft,
        OtherFields,
        PermissionLabel,
        RecordId,
        UserChanges,
    },
};
use serde_json::{Value, json};
use std::{num::NonZeroU32, slice};
use tokio::sync::Mutex;

/// Every test here holds this, because one of them deletes the activities of the whole site.
static ACTIVITIES: Mutex<()> = Mutex::const_new(());

/// The kinds of activity.
fn kinds(activities: &[Activity]) -> Vec<&str> {
    activities.iter().map(|activity| activity.activity_type.as_ref().unwrap().as_str()).collect()
}

/// The ids of the activities.
fn ids(activities: &[Activity]) -> Vec<&RecordId> {
    activities.iter().map(|activity| &activity.id).collect()
}

/// Checks that the arguments narrow a list of two or more activities the way they should. `$list` makes the call.
macro_rules! assert_narrowed {
    ($list:expr) => {
        let all = $list.send().await.unwrap();
        let [newest, second, ..] = all.as_slice() else {
            panic!("fewer than two activities: {all:?}");
        };
        assert_eq!($list.limit(1).offset(1).send().await.unwrap(), slice::from_ref(second));
        assert_eq!($list.before(newest.timestamp.unwrap()).send().await.unwrap(), all[1..]);
        assert_eq!($list.after(second.timestamp.unwrap()).send().await.unwrap(), slice::from_ref(newest));
    };
}

/// A new dataset whose title has been changed, once for each of `titles`.
async fn dataset(client: &Client<ReqwestTransport>, titles: &[&str]) -> RecordId {
    let draft = DatasetDraft::builder()
        .name(unused_name("active"))
        .owner_org("seeded-organization")
        .title("First");
    let created = client.datasets().create(&draft.build().unwrap()).send().await.unwrap();
    for title in titles {
        let changes = DatasetChanges::builder().title(*title).build().unwrap();
        client.datasets().patch(&created.id, &changes).send().await.unwrap();
    }
    created.id
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_activities_of_a_dataset_are_listed_narrowed_and_paged() {
    let _guard = ACTIVITIES.lock().await;
    for site in sites() {
        let client = admin(&site).await;
        let dataset = dataset(&client, &["Second", "Third"]).await;
        let activities = client.activities();
        let list = || activities.package_list(&dataset);
        let all = list().send().await.unwrap();
        assert_eq!(kinds(&all), ["changed package", "changed package", "new package"]);
        assert!(all.iter().all(|activity| activity.object_id.as_ref() == Some(&dataset)));

        assert_eq!(ids(&list().limit(1).offset(1).send().await.unwrap()), [&all[1].id]);
        assert_eq!(ids(&list().activity_types(["new package"]).send().await.unwrap()), [&all[2].id]);
        assert_eq!(
            ids(&list().exclude_activity_types(["new package"]).send().await.unwrap()),
            [&all[0].id, &all[1].id]
        );
        assert_eq!(list().include_hidden_activity().send().await.unwrap(), all);
        let none: [&str; 0] = [];
        assert_eq!(list().activity_types(none).send().await.unwrap(), all, "no type is no condition");

        // Both limits leave out an activity at exactly that time.
        let time = all[1].timestamp.unwrap();
        assert_eq!(ids(&list().before(time).send().await.unwrap()), [&all[2].id]);
        assert_eq!(ids(&list().after(time).send().await.unwrap()), [&all[0].id]);

        for limit in [1, 2, 3, 4] {
            assert_eq!(list().limit(limit).pages().try_collect().await.unwrap(), all, "pages of {limit}");
        }
        assert_eq!(list().limit(0).pages().try_collect().await.unwrap(), all);
        client.datasets().purge(&dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_activity_shows_the_dataset_and_what_changed_in_it() {
    let _guard = ACTIVITIES.lock().await;
    for site in sites() {
        let client = admin(&site).await;
        let dataset = dataset(&client, &["Second"]).await;
        let activities = client.activities();
        let listed = activities.package_list(&dataset).send().await.unwrap();
        let (changed, created) = (&listed[0], &listed[1]);
        assert_eq!(activities.show(&changed.id).send().await.unwrap().object_id.as_ref(), Some(&dataset));

        let data = activities.data_show(&changed.id).object_type(ActivityObjectType::Dataset).send().await.unwrap();
        assert_eq!(data.read::<Dataset>().unwrap().title.as_deref(), Some("Second"));
        let data = activities.data_show(&changed.id).send().await.unwrap();
        assert_eq!(data.read::<Value>().unwrap()["package"]["title"], "Second");
        let other = activities.data_show(&changed.id).object_type(ActivityObjectType::Group).send().await;
        assert_eq!(other.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));

        for (format, part) in [
            (DiffType::Unified, "+  \"title\": \"Second\""),
            (DiffType::Context, "!   \"title\": \"Second\""),
            (DiffType::Html, "<table"),
        ] {
            let diff = activities
                .diff(&changed.id, ActivityObjectType::Dataset)
                .diff_type(format)
                .send()
                .await
                .unwrap();
            assert!(diff.diff.contains(part), "{}", diff.diff);
            assert_eq!(diff.activities.len(), 2);
        }
        let first = activities.diff(&created.id, ActivityObjectType::Dataset).send().await.unwrap_err();
        assert_eq!(first.kind(), Some(&ActionErrorKind::NotFound));
        client.datasets().purge(&dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_activities_of_users_groups_and_organizations_are_listed() {
    let _guard = ACTIVITIES.lock().await;
    for site in sites() {
        let client = admin(&site).await;
        let activities = client.activities();
        let (user, own) = newcomer(&client, "active").await;
        let draft = GroupDraft::builder().name(unused_name("active-group")).build().unwrap();
        let group = client.groups().create(&draft).send().await.unwrap();
        let draft = DatasetDraft::builder()
            .name(unused_name("active"))
            .owner_org("seeded-organization")
            .groups([group.name.as_str()])
            .build();
        let dataset = client.datasets().create(&draft.unwrap()).send().await.unwrap().id;

        let of_user = activities.user_list(&user.id).send().await.unwrap();
        assert_eq!(kinds(&of_user), ["new user"]);
        assert_eq!(
            ids(&activities.user_list(&user.name).limit(5).pages().try_collect().await.unwrap()),
            ids(&of_user)
        );
        assert_eq!(
            own.activities().user_list(&user.id).before(of_user[0].timestamp.unwrap()).send().await.unwrap(),
            []
        );

        let of_group = activities.group_list(&group.name).send().await.unwrap();
        assert!(
            kinds(&of_group).contains(&"new group") && kinds(&of_group).contains(&"new package"),
            "{:?}",
            kinds(&of_group)
        );
        let narrowed = activities.group_list(&group.id).activity_types(["new group"]).include_hidden_activity().send();
        assert_eq!(kinds(&narrowed.await.unwrap()), ["new group"]);

        let changes = UserChanges::builder().fullname("Active").build().unwrap();
        own.users().patch(&user.id, &changes).send().await.unwrap();
        let draft = OrganizationDraft::builder().name(unused_name("active-organization")).build().unwrap();
        let organization = client.organizations().create(&draft).send().await.unwrap();
        let changes = OrganizationChanges::builder().title("Active").build().unwrap();
        client.organizations().patch(&organization.id, &changes).send().await.unwrap();
        assert_narrowed!(activities.user_list(&user.id));
        assert_narrowed!(activities.group_list(&group.id));
        assert_narrowed!(activities.organization_list(&organization.id).include_hidden_activity());
        client.organizations().purge(&organization.id).send().await.unwrap();

        let is_of_dataset = |activity: &Activity| activity.object_id.as_ref() == Some(&dataset);
        let of_organization = activities.organization_list("seeded-organization").activity_types(["new package"]).limit(100);
        assert!(of_organization.send().await.unwrap().iter().any(is_of_dataset));
        let recent = activities.recently_changed_packages_list().limit(50).pages().try_collect().await.unwrap();
        // Other tests move the activities along in the meantime, so one can be on two pages.
        assert!(recent.iter().any(is_of_dataset));

        client.datasets().purge(&dataset).send().await.unwrap();
        client.groups().purge(&group.id).send().await.unwrap();
        client.users().delete(&user.id).send().await.unwrap();
    }
}

/// Sends the site's e-mails. CKAN goes through all users, and refuses the call when another test deletes one of them in
/// the meantime.
async fn send_emails(client: &Client<ReqwestTransport>) {
    for _ in 0..20 {
        match client.activities().send_email_notifications().send().await {
            Ok(()) => return,
            Err(error) => assert_eq!(error.kind(), Some(&ActionErrorKind::Authorization), "{error:?}"),
        }
    }
    panic!("the site did not send its e-mails");
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dashboard_has_what_is_new_until_it_is_marked_as_seen() {
    let _guard = ACTIVITIES.lock().await;
    for site in sites() {
        let client = admin(&site).await;
        let dataset = dataset(&client, &[]).await;
        let (user, own) = newcomer(&client, "dashboard").await;
        own.follows().follow_dataset(&dataset).send().await.unwrap();
        let activities = own.activities();
        activities.dashboard_mark_old().send().await.unwrap();
        assert_eq!(activities.dashboard_new_count().send().await.unwrap(), 0);

        for title in ["Second", "Third"] {
            let changes = DatasetChanges::builder().title(title).build().unwrap();
            client.datasets().patch(&dataset, &changes).send().await.unwrap();
        }
        let listed = activities.dashboard_list().limit(2).send().await.unwrap();
        assert_eq!((kinds(&listed), listed[0].is_new), (vec!["changed package"; 2], Some(true)));
        assert_eq!(activities.dashboard_new_count().send().await.unwrap(), 2);
        assert_eq!(
            activities.dashboard_new_count().limit(1).send().await.unwrap(),
            1,
            "CKAN counts among one activity"
        );
        let last = listed[0].timestamp.unwrap();
        assert_eq!(activities.dashboard_new_count().before(last).send().await.unwrap(), 1);
        assert_eq!(activities.dashboard_new_count().after(last).send().await.unwrap(), 0);
        assert_eq!(activities.dashboard_new_count().offset(1).send().await.unwrap(), 1);
        assert_eq!(activities.dashboard_list().after(last).send().await.unwrap(), []);
        let earlier = activities.dashboard_list().before(last).limit(1).send().await.unwrap();
        assert_eq!(ids(&earlier), [&listed[1].id]);

        activities.dashboard_mark_old().send().await.unwrap();
        assert_eq!(activities.dashboard_new_count().send().await.unwrap(), 0);
        let seen = activities.dashboard_list().pages().try_collect().await.unwrap();
        assert!(seen.len() > 2 && seen.iter().all(|activity| activity.is_new == Some(false)));

        send_emails(&client).await;
        let refused = activities.send_email_notifications().send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        let nobody = site.anonymous().activities().dashboard_list().send().await.unwrap_err();
        assert_eq!(nobody.kind(), Some(&ActionErrorKind::Authorization));
        client.datasets().purge(&dataset).send().await.unwrap();
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_activity_is_created_with_the_labels_of_those_who_see_it() {
    let _guard = ACTIVITIES.lock().await;
    for site in sites() {
        let client = admin(&site).await;
        let dataset = dataset(&client, &[]).await;
        let data = OtherFields::try_new(&json!({ "package": { "title": "Invented" } })).unwrap();
        let create = || {
            let create = client.activities().create().user_id("org-editor").object_id(&dataset);
            create.activity_type("changed package").data(data.clone())
        };
        let created = create().send().await.unwrap().unwrap();
        let shown = client.activities().data_show(&created.id).object_type(ActivityObjectType::Dataset).send().await;
        assert_eq!(shown.unwrap().read::<Value>().unwrap()["title"], "Invented");

        let seen = async || site.anonymous().activities().package_list(&dataset).send().await.unwrap().len();
        let before = seen().await;
        let labelled = create().permission_labels(["public"]).send().await;
        if site.release.name == "2.10" {
            assert!(matches!(labelled, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        } else {
            assert_eq!(labelled.unwrap().unwrap().permission_labels, Some(vec![PermissionLabel::from("public")]));
            assert_eq!((before, seen().await), (1, 2), "without a label nobody else finds it");
        }
        let wrong = client
            .activities()
            .create()
            .user_id("org-editor")
            .object_id(&dataset)
            .activity_type("no such type");
        assert!(matches!(wrong.send().await.unwrap_err().kind(), Some(ActionErrorKind::Validation(_))));
        client.datasets().purge(&dataset).send().await.unwrap();
    }
}

/// The ids of the activities a dataset has left.
async fn left(client: &Client<ReqwestTransport>, dataset: &RecordId) -> Vec<RecordId> {
    let left = client.activities().package_list(dataset).send().await.unwrap();
    left.into_iter().map(|activity| activity.id).collect()
}

/// Checks each way to delete activities, on a site that has the calls for it.
async fn delete_activities(client: &Client<ReqwestTransport>) {
    const ONE: NonZeroU32 = NonZeroU32::MIN;
    let activities = client.activities();
    let first = dataset(client, &["Second", "Third", "Fourth"]).await;
    let second = dataset(client, &["Second"]).await;
    let listed = activities.package_list(&first).send().await.unwrap();
    let [fourth, third, changed, created] = listed.as_slice() else {
        panic!("another number of activities: {listed:?}");
    };

    activities.delete(&changed.id).send().await.unwrap();
    assert_eq!(left(client, &first).await, [&fourth.id, &third.id, &created.id].map(Clone::clone));
    let again = activities.delete(&changed.id).send().await.unwrap_err();
    assert_eq!(again.kind(), Some(&ActionErrorKind::NotFound));

    // Only the activity at exactly that time is in the range, and nothing is a day old.
    let time = third.timestamp.unwrap();
    activities.delete_between(time, time).batch_size(10).send().await.unwrap();
    assert_eq!(left(client, &first).await, [&fourth.id, &created.id].map(Clone::clone));
    activities.delete_older_than(ONE).batch_size(10).send().await.unwrap();
    assert_eq!((left(client, &first).await.len(), left(client, &second).await.len()), (2, 2));
    let backwards = activities.delete_between(time, created.timestamp.unwrap()).send().await.unwrap_err();
    assert!(matches!(backwards.kind(), Some(ActionErrorKind::Validation(_))));

    activities.delete_all_but_latest(ONE).send().await.unwrap();
    assert_eq!(left(client, &first).await, slice::from_ref(&fourth.id));
    assert_eq!(left(client, &second).await.len(), 1);

    let counts = activities.delete_counts().send().await.unwrap();
    assert!(counts.total >= 2 && counts.older_than_1_day == 0, "{counts:?}");
    activities.delete_all().batch_size(100).send().await.unwrap();
    assert_eq!((left(client, &first).await.len(), left(client, &second).await.len()), (0, 0));
    for dataset in [first, second] {
        client.datasets().purge(&dataset).send().await.unwrap();
    }
}

/// Checks that no deletion is sent to a site without those calls.
async fn refuse_to_delete(site: &Site, client: &Client<ReqwestTransport>) {
    let activities = client.activities();
    let refused = [
        activities.delete("a").send().await.map(|()| 0),
        activities.delete_older_than(NonZeroU32::MIN).send().await.map(|()| 0),
        activities.delete_all_but_latest(NonZeroU32::MIN).send().await.map(|()| 0),
        activities.delete_all().send().await.map(|()| 0),
        activities.delete_counts().send().await.map(|counts| counts.total),
    ];
    for result in refused {
        let error = result.unwrap_err();
        assert!(
            matches!(error, ClientError::Unsupported(Unsupported::OlderRelease { .. })),
            "{}",
            site.release.name
        );
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn activities_are_deleted_by_the_call_that_says_which() {
    let _guard = ACTIVITIES.lock().await;
    for site in sites() {
        let client = admin(&site).await;
        if site.release.name == "2.12" {
            delete_activities(&client).await;
            let refused = site.client("org-admin").activities().delete_all().send().await.unwrap_err();
            assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        } else {
            refuse_to_delete(&site, &client).await;
        }
    }
}
