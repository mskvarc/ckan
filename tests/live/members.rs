//! What belongs to groups, and the collaborators of datasets, on every test site.

use crate::{
    datasets::draft,
    people::newcomer,
    site::{admin, sites, unused_name},
};
use ckan::{
    http::ActionErrorKind,
    model::{Capacity, DatasetChanges, GroupDraft, MemberRole, MemberType},
};

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_members_of_an_organization_are_listed_by_kind_and_role() {
    for site in sites() {
        let client = admin(&site).await;
        let list = || client.members().list("seeded-organization");
        let users = list().object_type(MemberType::User).send().await.unwrap();
        assert!(users.len() >= 4 && users.iter().all(|member| member.object_type == MemberType::User));
        let editors = list().object_type(MemberType::User).capacity(Capacity::Editor).send().await.unwrap();
        let editor = client.users().show("org-editor").send().await.unwrap();
        // The role comes back in the site's own words, but the request doesn't use those.
        assert_eq!(
            editors.iter().map(|member| (&member.id, member.role.as_str())).collect::<Vec<_>>(),
            [(&editor.id, "Editor")]
        );
        assert!(list().send().await.unwrap().iter().any(|member| member.object_type == MemberType::Group));
        let missing = client.members().list(unused_name("missing")).send().await.unwrap_err();
        assert_eq!(missing.kind(), Some(&ActionErrorKind::NotFound));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_group_has_no_editors_among_its_roles() {
    for site in sites() {
        let client = site.anonymous();
        let values = |roles: Vec<MemberRole>| roles.into_iter().map(|role| role.value).collect::<Vec<_>>();
        let of_organization = client.members().roles_list().send().await.unwrap();
        assert_eq!(of_organization[0].text, "Admin");
        assert_eq!(values(of_organization), [Capacity::Admin, Capacity::Editor, Capacity::Member]);
        let of_group = client.members().roles_list().group_type("group").send().await.unwrap();
        assert_eq!(values(of_group), [Capacity::Admin, Capacity::Member]);
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dataset_and_a_parent_become_members_of_a_group() {
    for site in sites() {
        let client = admin(&site).await;
        let members = client.members();
        let (group, dataset) = (unused_name("joined"), unused_name("joining"));
        client
            .groups()
            .create(&GroupDraft::builder().name(&*group).build().unwrap())
            .send()
            .await
            .unwrap();
        let created = client.datasets().create(&draft(&dataset, "Joining")).send().await.unwrap();

        let create = members
            .create(&*group, &created.name)
            .object_type(MemberType::Package)
            .capacity(Capacity::Public);
        let membership = create.send().await.unwrap();
        assert_eq!((membership.table_id, membership.table_name), (created.id, MemberType::Package));
        let create = members
            .create(&*group, "seeded-parent-group")
            .object_type(MemberType::Group)
            .capacity(Capacity::Public);
        create.send().await.unwrap();
        let shown = client.groups().show(&*group).include_datasets().send().await.unwrap();
        assert_eq!(shown.packages.unwrap()[0].name.as_str(), &*dataset);
        assert_eq!(shown.groups.unwrap()[0].name.as_str(), "seeded-parent-group");

        // CKAN takes any text for a record's role, but refuses a kind of record it doesn't have.
        let odd = members
            .create(&*group, "org-editor")
            .object_type(MemberType::User)
            .capacity(Capacity::Other("curator".to_owned()));
        assert_eq!(odd.send().await.unwrap().capacity, Capacity::Other("curator".to_owned()));
        let odd = members
            .create(&*group, "org-editor")
            .object_type(MemberType::Other("robot".to_owned()))
            .capacity(Capacity::Public);
        assert!(odd.send().await.unwrap_err().kind().unwrap().is_validation());

        client.groups().purge(&*group).send().await.unwrap();
        client.datasets().purge(&*dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dataset_is_taken_out_of_a_group() {
    for site in sites() {
        let client = admin(&site).await;
        let (group, dataset) = (unused_name("left"), unused_name("leaving"));
        client.datasets().create(&draft(&dataset, "Leaving")).send().await.unwrap();
        let empty = GroupDraft::builder().name(&*group).build().unwrap();
        client.groups().create(&empty).packages([&*dataset]).send().await.unwrap();
        let delete = || client.members().delete(&*group, &*dataset).object_type(MemberType::Package).send();
        delete().await.unwrap();
        assert_eq!(client.groups().package_show(&*group).send().await.unwrap(), []);
        // This also succeeds for a dataset that isn't in the group.
        delete().await.unwrap();
        client.groups().purge(&*group).send().await.unwrap();
        client.datasets().purge(&*dataset).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_collaborator_edits_one_dataset_until_the_role_is_taken_away() {
    for site in sites() {
        let client = admin(&site).await;
        let collaborators = client.collaborators();
        let (user, of_user) = newcomer(&client, "collaborator").await;
        let dataset = unused_name("shared");
        let created = client.datasets().create(&draft(&dataset, "Shared")).send().await.unwrap();
        let changes = DatasetChanges::builder().notes("By the collaborator.").build().unwrap();
        assert!(of_user.datasets().patch(&*dataset, &changes).send().await.is_err());

        for role in [Capacity::Member, Capacity::Editor] {
            let given = collaborators.create(&*dataset, &user.name).capacity(role.clone()).send().await.unwrap();
            assert_eq!((given.package_id, given.user_id, given.capacity), (created.id.clone(), user.id.clone(), role));
        }
        of_user.datasets().patch(&*dataset, &changes).send().await.unwrap();
        // The test sites don't allow admins as collaborators.
        let refused = collaborators.create(&*dataset, &user.name).capacity(Capacity::Admin).send().await.unwrap_err();
        assert!(refused.kind().unwrap().is_validation());

        collaborators.delete(&*dataset, &user.name).send().await.unwrap();
        assert!(of_user.datasets().patch(&*dataset, &changes).send().await.is_err());
        client.datasets().purge(&*dataset).send().await.unwrap();
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn one_who_is_no_collaborator_cannot_be_taken_away() {
    for site in sites() {
        let client = admin(&site).await;
        let error = client.collaborators().delete("seeded-dataset", "org-member").send().await.unwrap_err();
        assert_eq!(error.kind(), Some(&ActionErrorKind::NotFound));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_collaborators_of_a_dataset_are_listed_for_the_admins_of_its_organization() {
    for site in sites() {
        let collaborator = admin(&site).await.users().show("collaborator").send().await.unwrap();
        let list = |user| site.client(user);
        let (org_admin, editor) = (list("org-admin"), list("org-editor"));
        let found = org_admin
            .collaborators()
            .list("seeded-dataset")
            .capacity(Capacity::Editor)
            .send()
            .await
            .unwrap();
        assert_eq!(found.iter().map(|one| &one.user_id).collect::<Vec<_>>(), [&collaborator.id]);
        let members = org_admin
            .collaborators()
            .list("seeded-dataset")
            .capacity(Capacity::Member)
            .send()
            .await
            .unwrap();
        assert!(members.iter().all(|one| one.user_id != collaborator.id));
        let refused = editor.collaborators().list("seeded-dataset").send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_user_sees_the_datasets_shared_with_them() {
    for site in sites() {
        let dataset = site.anonymous().datasets().show("seeded-dataset").send().await.unwrap();
        let own = site.client("collaborator");
        let found = own
            .collaborators()
            .list_for_user("collaborator")
            .capacity(Capacity::Editor)
            .send()
            .await
            .unwrap();
        assert_eq!(
            found.iter().map(|one| (&one.package_id, &one.capacity)).collect::<Vec<_>>(),
            [(&dataset.id, &Capacity::Editor)]
        );
        let refused = site.client("outsider").collaborators().list_for_user("collaborator").send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
    }
}
