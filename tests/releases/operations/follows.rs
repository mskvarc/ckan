//! Operations for following things, and for seeing who follows what.

use crate::replay::{assert_whole, assert_whole_but_for_nulls, exchanges, read, replayed};
use ckan::{
    http::operation::{
        AmFollowingDataset,
        AmFollowingGroup,
        AmFollowingUser,
        DatasetFolloweeCount,
        DatasetFolloweeList,
        DatasetFollowerCount,
        DatasetFollowerList,
        FollowDataset,
        FollowGroup,
        FollowUser,
        FolloweeCount,
        FolloweeList,
        GroupFolloweeCount,
        GroupFolloweeList,
        GroupFollowerCount,
        GroupFollowerList,
        OrganizationFolloweeCount,
        OrganizationFolloweeList,
        OrganizationFollowerCount,
        OrganizationFollowerList,
        UnfollowDataset,
        UnfollowGroup,
        UnfollowUser,
        UserFolloweeCount,
        UserFolloweeList,
        UserFollowerCount,
        UserFollowerList,
    },
    model::{Followed, Followee},
};

/// Generates a test for the three calls that follow something, stop following it, and ask about it.
macro_rules! following {
    ($($test:ident: $follow:ident $unfollow:ident $am_following:ident $follow_name:literal $unfollow_name:literal $am_following_name:literal $object:literal;)*) => {
        $(
            #[test]
            fn $test() {
                for exchange in exchanges($am_following_name) {
                    assert!(!replayed(&$am_following::builder($object).build(), &exchange));
                }
                for exchange in exchanges(concat!($am_following_name, ".yes")) {
                    assert!(replayed(&$am_following::builder($object).build(), &exchange));
                }
                let follow = $follow::builder($object).build();
                for exchange in exchanges($follow_name) {
                    let follows = replayed(&follow, &exchange);
                    assert_whole(&follows, exchange.response.success());
                    assert_ne!(follows.follower_id, follows.object_id);
                }
                for exchange in exchanges(concat!($follow_name, ".again")) {
                    if exchange.release == "2.10" {
                        assert!(read(&follow, &exchange).unwrap_err().action_error().unwrap().kind.is_validation());
                    } else {
                        replayed(&follow, &exchange);
                    }
                }
                let unfollow = $unfollow::builder($object).build();
                for exchange in exchanges($unfollow_name) {
                    replayed(&unfollow, &exchange);
                }
                for exchange in exchanges(concat!($unfollow_name, ".not-followed")) {
                    if exchange.release == "2.10" {
                        assert!(read(&unfollow, &exchange).unwrap_err().action_error().unwrap().kind.is_not_found());
                    } else {
                        replayed(&unfollow, &exchange);
                    }
                }
            }
        )*
    };
}

following! {
    a_dataset_is_followed_and_unfollowed: FollowDataset UnfollowDataset AmFollowingDataset
        "follow_dataset" "unfollow_dataset" "am_following_dataset" "seeded-related-dataset";
    a_group_is_followed_and_unfollowed: FollowGroup UnfollowGroup AmFollowingGroup
        "follow_group" "unfollow_group" "am_following_group" "seeded-parent-group";
    a_user_is_followed_and_unfollowed: FollowUser UnfollowUser AmFollowingUser
        "follow_user" "unfollow_user" "am_following_user" "org-admin";
}

/// Generates a test for the count and the list of something's followers.
macro_rules! followers {
    ($($test:ident: $count:ident $list:ident $count_name:literal $list_name:literal $object:literal;)*) => {
        $(
            #[test]
            fn $test() {
                for exchange in exchanges($count_name) {
                    assert_eq!(replayed(&$count::builder($object).build(), &exchange), 1);
                }
                for exchange in exchanges($list_name) {
                    let followers = replayed(&$list::builder($object).build(), &exchange);
                    assert_whole_but_for_nulls(&followers, exchange.response.success());
                    assert_eq!(followers[0].name.as_str(), "outsider");
                }
            }
        )*
    };
}

followers! {
    the_followers_of_a_dataset: DatasetFollowerCount DatasetFollowerList "dataset_follower_count" "dataset_follower_list" "seeded-dataset";
    the_followers_of_a_group: GroupFollowerCount GroupFollowerList "group_follower_count" "group_follower_list" "seeded-group";
    the_followers_of_an_organization: OrganizationFollowerCount OrganizationFollowerList
        "organization_follower_count" "organization_follower_list" "seeded-organization";
    the_followers_of_a_user: UserFollowerCount UserFollowerList "user_follower_count" "user_follower_list" "org-editor";
}

/// Generates a test for the count and the list of what a user follows, one kind at a time. `$several` is what CKAN
/// counts for a user who follows two datasets, one group, two organizations and three users.
macro_rules! followees {
    ($($test:ident: $count:ident $list:ident $count_name:literal $list_name:literal $object:literal $several:literal;)*) => {
        $(
            #[test]
            fn $test() {
                for exchange in exchanges($count_name) {
                    assert_eq!(replayed(&$count::builder("outsider").build(), &exchange), 1);
                }
                for exchange in exchanges(concat!($count_name, ".several")) {
                    assert_eq!(replayed(&$count::builder("recorded-follower").build(), &exchange), $several);
                }
                for exchange in exchanges($list_name) {
                    let followees = replayed(&$list::builder("outsider").build(), &exchange);
                    assert_whole_but_for_nulls(&followees, exchange.response.success());
                    assert_eq!(followees[0].name.as_str(), $object);
                }
            }
        )*
    };
}

followees! {
    the_datasets_a_user_follows_are_counted_wrongly: DatasetFolloweeCount DatasetFolloweeList
        "dataset_followee_count" "dataset_followee_list" "seeded-dataset" 1;
    the_groups_a_user_follows: GroupFolloweeCount GroupFolloweeList "group_followee_count" "group_followee_list" "seeded-group" 1;
    the_organizations_a_user_follows: OrganizationFolloweeCount OrganizationFolloweeList
        "organization_followee_count" "organization_followee_list" "seeded-organization" 2;
    the_users_a_user_follows_are_counted_wrongly: UserFolloweeCount UserFolloweeList
        "user_followee_count" "user_followee_list" "org-editor" 1;
}

#[test]
fn followee_count_depends_on_how_the_user_is_named() {
    for exchange in exchanges("followee_count.several") {
        assert_eq!(replayed(&FolloweeCount::builder("recorded-follower").build(), &exchange), 1);
    }
    for exchange in exchanges("followee_count.several-by-id") {
        let id = exchange.request["body"]["id"].as_str().unwrap();
        assert_eq!(replayed(&FolloweeCount::builder(id).build(), &exchange), 3);
    }
    for exchange in exchanges("followee_count") {
        assert_eq!(replayed(&FolloweeCount::builder("outsider").build(), &exchange), 1);
    }
}

/// A followee's kind and name.
fn named(followee: &Followee) -> (&'static str, &str) {
    match &followee.object {
        Followed::User(user) => ("user", user.name.as_str()),
        Followed::Dataset(dataset) => ("dataset", dataset.name.as_str()),
        Followed::Group(group) => ("group", group.name.as_str()),
        Followed::Organization(organization) => ("organization", organization.name.as_str()),
        other @ (Followed::Other { .. } | _) => panic!("{other:?} is of no kind that CKAN has"),
    }
}

#[test]
fn followee_list_returns_each_kind_as_its_own_type() {
    for exchange in exchanges("followee_list") {
        let followees = replayed(&FolloweeList::builder("outsider").build(), &exchange);
        for (followee, recorded) in followees.iter().zip(exchange.response.success().as_array().unwrap()) {
            assert_eq!(
                (named(followee).0, followee.display_name.as_deref()),
                (recorded["type"].as_str().unwrap(), recorded["display_name"].as_str())
            );
            match &followee.object {
                Followed::User(user) => assert_whole_but_for_nulls(user, &recorded["dict"]),
                Followed::Dataset(dataset) => assert_whole_but_for_nulls(dataset, &recorded["dict"]),
                Followed::Group(group) => assert_whole_but_for_nulls(group, &recorded["dict"]),
                Followed::Organization(organization) => assert_whole_but_for_nulls(organization, &recorded["dict"]),
                other @ (Followed::Other { .. } | _) => panic!("{other:?} is of no kind that CKAN has"),
            }
        }
        let mut kinds: Vec<_> = followees.iter().map(named).collect();
        kinds.sort_unstable();
        assert_eq!(
            kinds,
            [
                ("dataset", "seeded-dataset"),
                ("group", "seeded-group"),
                ("organization", "seeded-organization"),
                ("user", "org-editor")
            ]
        );
    }
    for exchange in exchanges("followee_list.filtered") {
        let followees = replayed(&FolloweeList::builder("outsider").q("seeded").build(), &exchange);
        assert!(followees.iter().all(|followee| followee.display_name.as_deref().unwrap().starts_with("Seeded")));
    }
    for exchange in exchanges("followee_list.several") {
        assert_eq!(replayed(&FolloweeList::builder("recorded-follower").build(), &exchange).len(), 8);
    }
}
