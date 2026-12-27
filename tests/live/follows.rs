//! Who follows what, on every test site.

use crate::{
    datasets::draft,
    people::newcomer,
    site::{admin, sites, unused_name},
};
use ckan::{
    client::{Client, ReqwestTransport},
    http::ActionErrorKind,
    model::{Followed, GroupDraft, OrganizationDraft, RecordId, User},
};

/// One record of each kind, which nobody follows yet.
struct Records {
    admin: Client<ReqwestTransport>,
    dataset: RecordId,
    group: RecordId,
    organization: RecordId,
    user: User,
}

impl Records {
    /// Creates the records.
    async fn new(admin: Client<ReqwestTransport>) -> Records {
        let name = unused_name("followed");
        let group = GroupDraft::builder().name(format!("{name}-group")).build().unwrap();
        let organization = OrganizationDraft::builder().name(format!("{name}-organization")).build().unwrap();
        Records {
            dataset: admin.datasets().create(&draft(&name, "Followed")).send().await.unwrap().id,
            group: admin.groups().create(&group).send().await.unwrap().id,
            organization: admin.organizations().create(&organization).send().await.unwrap().id,
            user: newcomer(&admin, "followed").await.0,
            admin,
        }
    }

    /// Makes the user of `client` follow every record.
    async fn followed_by(&self, client: &Client<ReqwestTransport>) {
        let follows = client.follows();
        follows.follow_dataset(&self.dataset).send().await.unwrap();
        follows.follow_group(&self.group).send().await.unwrap();
        follows.follow_group(&self.organization).send().await.unwrap();
        follows.follow_user(&self.user.id).send().await.unwrap();
    }

    /// Removes the records and a user who follows them.
    async fn remove(self, follower: &User) {
        self.admin.datasets().purge(self.dataset).send().await.unwrap();
        self.admin.groups().purge(self.group).send().await.unwrap();
        self.admin.organizations().purge(self.organization).send().await.unwrap();
        for user in [&self.user, follower] {
            self.admin.users().delete(&user.id).send().await.unwrap();
        }
    }
}

/// Generates the tests for the three calls that follow something, stop following it, and ask about it.
macro_rules! following {
    ($($kind:ident: $follow:ident $unfollow:ident $am_following:ident $record:expr;)*) => {
        $(
            mod $kind {
                use super::*;

                #[tokio::test]
                #[ignore = "needs the test sites"]
                async fn one_is_followed() {
                    for site in sites() {
                        let records = Records::new(admin(&site).await).await;
                        let (follower, client) = newcomer(&records.admin, "follower").await;
                        let object: fn(&Records) -> &RecordId = $record;
                        let follow = client.follows().$follow(object(&records)).send().await.unwrap();
                        assert_eq!((&follow.follower_id, &follow.object_id), (&follower.id, object(&records)));
                        // 2.10 refuses to follow it again, but later releases answer with what's already there.
                        let again = client.follows().$follow(object(&records)).send().await;
                        match site.release.name.as_str() {
                            "2.10" => assert!(again.unwrap_err().kind().unwrap().is_validation()),
                            _ => assert_eq!(again.unwrap(), follow),
                        }
                        records.remove(&follower).await;
                    }
                }

                #[tokio::test]
                #[ignore = "needs the test sites"]
                async fn one_is_no_longer_followed() {
                    for site in sites() {
                        let records = Records::new(admin(&site).await).await;
                        let (follower, client) = newcomer(&records.admin, "follower").await;
                        records.followed_by(&client).await;
                        let object: fn(&Records) -> &RecordId = $record;
                        client.follows().$unfollow(object(&records)).send().await.unwrap();
                        // 2.10 says that it isn't followed, but later releases don't.
                        let again = client.follows().$unfollow(object(&records)).send().await;
                        match site.release.name.as_str() {
                            "2.10" => assert_eq!(again.unwrap_err().kind(), Some(&ActionErrorKind::NotFound)),
                            _ => again.unwrap(),
                        }
                        records.remove(&follower).await;
                    }
                }

                #[tokio::test]
                #[ignore = "needs the test sites"]
                async fn the_caller_asks_whether_one_is_followed() {
                    for site in sites() {
                        let records = Records::new(admin(&site).await).await;
                        let (follower, client) = newcomer(&records.admin, "follower").await;
                        let object: fn(&Records) -> &RecordId = $record;
                        assert!(!client.follows().$am_following(object(&records)).send().await.unwrap());
                        records.followed_by(&client).await;
                        assert!(client.follows().$am_following(object(&records)).send().await.unwrap());
                        client.follows().$unfollow(object(&records)).send().await.unwrap();
                        assert!(!client.follows().$am_following(object(&records)).send().await.unwrap());
                        let nobody = site.anonymous().follows().$am_following(object(&records)).send().await.unwrap_err();
                        assert_eq!(nobody.kind(), Some(&ActionErrorKind::Authorization));
                        records.remove(&follower).await;
                    }
                }
            }
        )*
    };
}

following! {
    datasets: follow_dataset unfollow_dataset am_following_dataset |records| &records.dataset;
    groups: follow_group unfollow_group am_following_group |records| &records.group;
    organizations: follow_group unfollow_group am_following_group |records| &records.organization;
    users: follow_user unfollow_user am_following_user |records| &records.user.id;
}

/// Generates the tests for the calls that count and list a record's followers.
macro_rules! followers {
    ($($kind:ident: $count:ident $list:ident $record:expr;)*) => {
        $(
            mod $kind {
                use super::*;

                #[tokio::test]
                #[ignore = "needs the test sites"]
                async fn followers_are_counted_for_everyone() {
                    for site in sites() {
                        let records = Records::new(admin(&site).await).await;
                        let (follower, client) = newcomer(&records.admin, "follower").await;
                        let object: fn(&Records) -> &RecordId = $record;
                        let anonymous = site.anonymous();
                        assert_eq!(anonymous.follows().$count(object(&records)).send().await.unwrap(), 0);
                        records.followed_by(&client).await;
                        assert_eq!(anonymous.follows().$count(object(&records)).send().await.unwrap(), 1);
                        records.remove(&follower).await;
                    }
                }

                #[tokio::test]
                #[ignore = "needs the test sites"]
                async fn followers_are_listed_for_a_sysadmin() {
                    for site in sites() {
                        let records = Records::new(admin(&site).await).await;
                        let (follower, client) = newcomer(&records.admin, "follower").await;
                        let object: fn(&Records) -> &RecordId = $record;
                        records.followed_by(&client).await;
                        let followers = records.admin.follows().$list(object(&records)).send().await.unwrap();
                        assert_eq!(followers.iter().map(|user| &user.id).collect::<Vec<_>>(), [&follower.id]);
                        let refused = client.follows().$list(object(&records)).send().await.unwrap_err();
                        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
                        records.remove(&follower).await;
                    }
                }
            }
        )*
    };
}

followers! {
    of_a_dataset: dataset_follower_count dataset_follower_list |records| &records.dataset;
    of_a_group: group_follower_count group_follower_list |records| &records.group;
    of_an_organization: organization_follower_count organization_follower_list |records| &records.organization;
    of_a_user: user_follower_count user_follower_list |records| &records.user.id;
}

/// Makes a new user follow two datasets, one group, two organizations and three users, and hands that user's client to
/// `check`.
async fn with_followees(admin: Client<ReqwestTransport>, check: impl AsyncFn(&Client<ReqwestTransport>, &User)) {
    let (follower, client) = newcomer(&admin, "following").await;
    let follows = client.follows();
    for dataset in ["seeded-dataset", "seeded-related-dataset"] {
        follows.follow_dataset(dataset).send().await.unwrap();
    }
    for group in ["seeded-group", "seeded-organization", "seeded-parent-organization"] {
        follows.follow_group(group).send().await.unwrap();
    }
    for user in ["org-admin", "org-editor", "org-member"] {
        follows.follow_user(user).send().await.unwrap();
    }
    check(&client, &follower).await;
    admin.users().delete(&follower.id).send().await.unwrap();
}

/// Generates the tests for the calls that count and list what a user follows, one kind at a time. `$counted` is what
/// CKAN answers for two datasets, one group, two organizations and three users.
macro_rules! followees {
    ($($kind:ident: $count:ident $counted:literal $list:ident $names:expr;)*) => {
        $(
            mod $kind {
                use super::*;

                #[tokio::test]
                #[ignore = "needs the test sites"]
                async fn followees_are_counted_as_ckan_does_it() {
                    for site in sites() {
                        with_followees(admin(&site).await, async |client, follower| {
                            assert_eq!(client.follows().$count(&follower.name).send().await.unwrap(), $counted);
                            assert_eq!(client.follows().$count(&follower.id).send().await.unwrap(), $counted);
                        })
                        .await;
                    }
                }

                #[tokio::test]
                #[ignore = "needs the test sites"]
                async fn followees_are_listed_for_the_user() {
                    for site in sites() {
                        with_followees(admin(&site).await, async |client, follower| {
                            let followees = client.follows().$list(&follower.name).send().await.unwrap();
                            let mut names: Vec<&str> = followees.iter().map(|followee| followee.name.as_str()).collect();
                            names.sort_unstable();
                            assert_eq!(names, $names);
                            let refused = site.client("outsider").follows().$list(&follower.name).send().await.unwrap_err();
                            assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
                        })
                        .await;
                    }
                }
            }
        )*
    };
}

followees! {
    followed_datasets: dataset_followee_count 1 dataset_followee_list ["seeded-dataset", "seeded-related-dataset"];
    followed_groups: group_followee_count 1 group_followee_list ["seeded-group"];
    followed_organizations: organization_followee_count 2 organization_followee_list ["seeded-organization", "seeded-parent-organization"];
    followed_users: user_followee_count 1 user_followee_list ["org-admin", "org-editor", "org-member"];
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn everything_a_user_follows_is_listed_and_counted_wrongly() {
    for site in sites() {
        with_followees(admin(&site).await, async |client, follower| {
            let follows = client.follows();
            let all = follows.followee_list(&follower.name).send().await.unwrap();
            assert_eq!(all.len(), 8);
            let users = all.iter().filter(|followee| matches!(followee.object, Followed::User(_)));
            assert_eq!(
                users.map(|followee| followee.display_name.as_deref().unwrap()).collect::<Vec<_>>(),
                ["Edgar Editor", "Mona Member", "Olga Admin"]
            );
            let organizations = all.iter().filter(|followee| matches!(followee.object, Followed::Organization(_)));
            assert_eq!(organizations.count(), 2);
            let started = follows.followee_list(&follower.name).q("seeded pa").send().await.unwrap();
            assert_eq!(started.len(), 1);

            assert_eq!(follows.followee_count(&follower.name).send().await.unwrap(), 1);
            assert_eq!(follows.followee_count(&follower.id).send().await.unwrap(), 3);
        })
        .await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn nobody_follows_themselves_or_what_is_not_there() {
    for site in sites() {
        let client = site.client("org-member");
        assert!(
            client
                .follows()
                .follow_user("org-member")
                .send()
                .await
                .unwrap_err()
                .kind()
                .unwrap()
                .is_validation()
        );
        assert!(client.follows().follow_dataset(unused_name("missing")).send().await.is_err());
    }
}
