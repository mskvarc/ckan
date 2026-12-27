//! What only groups or only organizations have, and what happens when you take one for the other, on every test site.

use crate::{
    datasets::{ORGANIZATION, draft},
    people::newcomer,
    site::{admin, sites, unused_name},
};
use ckan::{
    http::ActionErrorKind,
    model::{Capacity, DatasetChanges, DatasetDraft, GroupChanges, GroupDataset, GroupDraft, OrganizationDraft, Permission, ResourceDraft, State},
};

/// A group draft with only a name.
fn group(name: &str) -> GroupDraft {
    GroupDraft::builder().name(name).build().unwrap()
}

/// An organization draft with only a name.
fn organization(name: &str) -> OrganizationDraft {
    OrganizationDraft::builder().name(name).build().unwrap()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_group_is_written_with_its_datasets() {
    for site in sites() {
        let client = admin(&site).await;
        let (groups, datasets) = (client.groups(), client.datasets());
        let (name, first, second) = (unused_name("collected"), unused_name("first"), unused_name("second"));
        for dataset in [&first, &second] {
            datasets.create(&draft(dataset, "Collected")).send().await.unwrap();
        }
        let names = async || -> Vec<String> {
            let found = groups.package_show(&*name).send().await.unwrap();
            found.iter().map(|dataset| dataset.name.to_string()).collect()
        };
        groups.create(&group(&name)).packages([&*first]).send().await.unwrap();
        assert_eq!(names().await, [&*first]);

        // An update that doesn't say what happens to the datasets keeps them, on every release.
        let updated = groups
            .update(&*name, &group(&name))
            .users([("org-admin", Capacity::Admin)])
            .send()
            .await
            .unwrap();
        assert_eq!(updated.packages.unwrap().len(), 1);
        let whole = group(&name);
        let update = groups.update(&*name, &whole).users([("org-admin", Capacity::Admin)]);
        update.packages([&*second]).send().await.unwrap();
        assert_eq!(names().await, [&*second]);
        let nothing = GroupChanges::builder().build().unwrap();
        groups.patch(&*name, &nothing).packages([] as [GroupDataset; 0]).send().await.unwrap();
        assert_eq!(names().await, [] as [&str; 0]);

        groups.purge(&*name).send().await.unwrap();
        for dataset in [&first, &second] {
            datasets.purge(&**dataset).send().await.unwrap();
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_group_shows_ten_datasets_and_package_show_as_many_as_it_is_asked_for() {
    for site in sites() {
        let client = admin(&site).await;
        let (groups, datasets) = (client.groups(), client.datasets());
        let name = unused_name("many");
        groups.create(&group(&name)).send().await.unwrap();
        let mut names = Vec::new();
        for _ in 0..12 {
            let dataset = unused_name("one-of-many");
            let draft = DatasetDraft::builder()
                .name(&*dataset)
                .owner_org(ORGANIZATION)
                .groups([&*name])
                .build()
                .unwrap();
            datasets.create(&draft).send().await.unwrap();
            names.push(dataset);
        }
        let shown = groups.show(&*name).include_datasets().send().await.unwrap();
        assert_eq!((shown.packages.unwrap().len(), shown.package_count), (10, Some(12)));
        assert_eq!(groups.package_show(&*name).send().await.unwrap().len(), 10);
        assert_eq!(groups.package_show(&*name).limit(11).send().await.unwrap().len(), 11);
        for dataset in &names {
            datasets.purge(&**dataset).send().await.unwrap();
        }
        groups.purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dataset_in_a_group_or_an_organization_says_which_of_its_lists_came() {
    for site in sites() {
        let client = admin(&site).await;
        let (groups, organizations, datasets) = (client.groups(), client.organizations(), client.datasets());
        let (name, owner, dataset) = (unused_name("showing"), unused_name("showing-owner"), unused_name("shown"));
        groups.create(&group(&name)).send().await.unwrap();
        organizations.create(&organization(&owner)).send().await.unwrap();
        let draft = DatasetDraft::builder()
            .name(&*dataset)
            .owner_org(&*owner)
            .groups([&*name])
            .tags(["shown"])
            .extras([("frequency", "monthly")])
            .build()
            .unwrap();
        let link = ResourceDraft::builder().url("https://example.org/a.csv").build();
        let created = datasets.create(&draft).resources([link]).send().await.unwrap();

        let of_group = groups.show(&*name).include_datasets().send().await.unwrap().packages.unwrap();
        let of_organization = organizations.show(&*owner).include_datasets().send().await.unwrap().packages.unwrap();
        for shown in [of_group, of_organization] {
            assert_eq!(shown.iter().map(|dataset| &dataset.id).collect::<Vec<_>>(), [&created.id]);
            let shown = &shown[0];
            let lists = [
                shown.resources.as_ref().map(Vec::len),
                shown.tags.as_ref().map(Vec::len),
                shown.groups.as_ref().map(Vec::len),
                shown.extras.as_ref().map(Vec::len),
            ];
            // CKAN 2.10 leaves out every list that has something in it.
            let expected = if site.release.name == "2.10" { None } else { Some(1) };
            assert_eq!(lists, [expected; 4], "{}", site.release.name);
            assert_eq!(shown.relationships_as_subject.as_ref().map(Vec::len), Some(0));
        }
        datasets.purge(&*dataset).send().await.unwrap();
        groups.purge(&*name).send().await.unwrap();
        organizations.purge(&*owner).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_user_may_add_datasets_to_the_groups_with_a_role() {
    for site in sites() {
        let client = admin(&site).await;
        let (user, of_user) = newcomer(&client, "in-groups").await;
        let name = unused_name("managed");
        client
            .groups()
            .create(&group(&name))
            .users([(&user.name, Capacity::Member)])
            .send()
            .await
            .unwrap();
        let managed = of_user.groups().list_authz().send().await.unwrap();
        assert_eq!(managed.iter().map(|group| group.name.as_str()).collect::<Vec<_>>(), [&*name]);
        // A sysadmin may add datasets to every group, even one they have no role in.
        let nothing = GroupChanges::builder().build().unwrap();
        let has = async |by_role: bool| {
            let list = client.groups().list_authz().maybe_am_member(by_role.then_some(()));
            list.send().await.unwrap().iter().any(|group| group.name.as_str() == &*name)
        };
        assert!(has(false).await && has(true).await);
        client
            .groups()
            .patch(&*name, &nothing)
            .users([(&user.name, Capacity::Member)])
            .send()
            .await
            .unwrap();
        assert!(has(false).await && !has(true).await);
        assert_eq!(site.anonymous().groups().list_authz().send().await.unwrap(), []);

        let counted = of_user.groups().list_authz().include_dataset_count().include_member_count().send().await;
        if site.release.name == "2.10" {
            assert!(counted.is_err());
            assert_eq!(managed[0].package_count, Some(0));
        } else {
            let counted = &counted.unwrap()[0];
            assert_eq!((counted.package_count, counted.member_count), (Some(0), Some(1)));
        }
        client.groups().purge(&*name).send().await.unwrap();
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_admin_of_a_parent_is_one_of_the_organizations_below_it() {
    for site in sites() {
        let client = admin(&site).await;
        let organizations = client.organizations();
        let (user, of_user) = newcomer(&client, "above").await;
        let (parent, child) = (unused_name("parent"), unused_name("child"));
        organizations
            .create(&organization(&parent))
            .users([(&user.name, Capacity::Admin)])
            .send()
            .await
            .unwrap();
        let below = OrganizationDraft::builder().name(&*child).groups([&*parent]).build().unwrap();
        organizations.create(&below).send().await.unwrap();

        let found = of_user
            .organizations()
            .list_for_user()
            .permission(Permission::CreateDataset)
            .send()
            .await
            .unwrap();
        let mut found: Vec<_> = found.into_iter().map(|one| (one.name.to_string(), one.capacity.unwrap())).collect();
        found.sort_by(|(first, _), (second, _)| first.cmp(second));
        assert_eq!(found, [(child.clone(), Capacity::Admin), (parent.clone(), Capacity::Admin)]);
        // A sysadmin can name the user, and an admin even has a permission that CKAN doesn't know.
        let by_admin = organizations.list_for_user().id(&user.id).include_dataset_count().send().await.unwrap();
        assert_eq!((by_admin.len(), by_admin[0].package_count), (2, Some(0)));
        let unknown = of_user.organizations().list_for_user().permission(Permission::Other("juggle".to_owned()));
        assert_eq!(unknown.send().await.unwrap().len(), 2);
        let counted = of_user.organizations().list_for_user().include_member_count().send().await;
        assert_eq!(counted.is_err(), site.release.name == "2.10");

        for name in [&child, &parent] {
            organizations.purge(&**name).send().await.unwrap();
        }
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_organization_with_a_dataset_is_removed_only_by_the_actions_of_groups() {
    for site in sites() {
        let client = admin(&site).await;
        let (organizations, datasets) = (client.organizations(), client.datasets());
        let (name, dataset) = (unused_name("owner"), unused_name("owned"));
        organizations.create(&organization(&name)).send().await.unwrap();
        let owned = DatasetDraft::builder().name(&*dataset).owner_org(&*name).build().unwrap();
        datasets.create(&owned).send().await.unwrap();
        assert!(organizations.delete(&*name).send().await.unwrap_err().kind().unwrap().is_validation());
        assert!(organizations.purge(&*name).send().await.unwrap_err().kind().unwrap().is_validation());

        client.groups().delete(&*name).send().await.unwrap();
        assert_eq!(organizations.show(&*name).send().await.unwrap().state, Some(State::Deleted));
        client.groups().purge(&*name).send().await.unwrap();
        assert_eq!(organizations.show(&*name).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
        // The dataset still names an organization that isn't there any more.
        let changes = DatasetChanges::builder().title("Changed").build().unwrap();
        assert!(datasets.patch(&*dataset, &changes).send().await.unwrap_err().kind().unwrap().is_validation());
        let rescued = DatasetChanges::builder().owner_org(ORGANIZATION).build().unwrap();
        datasets.patch(&*dataset, &rescued).send().await.unwrap();
        datasets.purge(&*dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_organization_that_is_a_group_is_no_organization() {
    for site in sites() {
        let client = admin(&site).await;
        let name = unused_name("kind");
        client.groups().create(&group(&name)).send().await.unwrap();
        assert_eq!(
            client.organizations().show(&*name).send().await.unwrap_err().kind(),
            Some(&ActionErrorKind::NotFound)
        );
        // Groups and organizations share their names.
        assert!(
            client
                .organizations()
                .create(&organization(&name))
                .send()
                .await
                .unwrap_err()
                .kind()
                .unwrap()
                .is_validation()
        );
        // The actions that remove one don't tell them apart.
        client.organizations().delete(&*name).send().await.unwrap();
        client.organizations().purge(&*name).send().await.unwrap();
        assert_eq!(client.groups().show(&*name).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
    }
}
