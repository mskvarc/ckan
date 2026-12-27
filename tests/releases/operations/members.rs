//! Operations on what belongs to a group, and on a dataset's collaborators.

use crate::replay::{assert_whole, exchanges, replayed};
use ckan::{
    http::operation::{
        MemberCreate,
        MemberDelete,
        MemberList,
        MemberRolesList,
        PackageCollaboratorCreate,
        PackageCollaboratorDelete,
        PackageCollaboratorList,
        PackageCollaboratorListForUser,
    },
    model::{Capacity, MemberType},
};

#[test]
fn member_list_reads_each_member_from_an_array_of_three() {
    for exchange in exchanges("member_list") {
        let members = replayed(&MemberList::builder("seeded-organization").object_type(MemberType::User).build(), &exchange);
        assert_whole(&members, exchange.response.success());
        assert!(members.iter().all(|member| member.object_type == MemberType::User));
        assert!(members.iter().any(|member| member.role == "Editor"));
    }
    for exchange in exchanges("member_list.every-type") {
        let members = replayed(&MemberList::builder("seeded-group").build(), &exchange);
        assert_whole(&members, exchange.response.success());
        for object_type in [MemberType::User, MemberType::Package, MemberType::Group] {
            assert!(members.iter().any(|member| member.object_type == object_type), "{object_type:?}");
        }
    }
    for exchange in exchanges("member_list.capacity") {
        let list = MemberList::builder("seeded-organization")
            .object_type(MemberType::User)
            .capacity(Capacity::Admin);
        assert!(replayed(&list.build(), &exchange).iter().all(|member| member.role == "Admin"));
    }
}

#[test]
fn member_roles_list_has_no_editor_for_a_group() {
    let roles = |name, group_type: &str| {
        let lists = exchanges(name).into_iter().map(|exchange| {
            let roles = replayed(&MemberRolesList::builder().group_type(group_type).build(), &exchange);
            assert_whole(&roles, exchange.response.success());
            roles.into_iter().map(|role| role.value).collect::<Vec<_>>()
        });
        lists.collect::<Vec<_>>()
    };
    let all = vec![Capacity::Admin, Capacity::Editor, Capacity::Member];
    assert_eq!(roles("member_roles_list", "organization"), vec![all; 3]);
    assert_eq!(roles("member_roles_list.group", "group"), vec![vec![Capacity::Admin, Capacity::Member]; 3]);
}

#[test]
fn a_dataset_becomes_a_member_of_a_group_and_is_taken_out() {
    for exchange in exchanges("member_create") {
        let create = MemberCreate::builder("seeded-group", "recorded-member")
            .object_type(MemberType::Package)
            .capacity(Capacity::Public);
        let membership = replayed(&create.build(), &exchange);
        assert_whole(&membership, exchange.response.success());
        assert_eq!((membership.table_name, membership.capacity), (MemberType::Package, Capacity::Public));
    }
    for exchange in exchanges("member_delete") {
        let delete = MemberDelete::builder("seeded-group", "recorded-member")
            .object_type(MemberType::Package)
            .build();
        replayed(&delete, &exchange);
    }
}

#[test]
fn package_collaborator_list_lists_the_users_of_a_dataset() {
    for exchange in exchanges("package_collaborator_list") {
        let collaborators = replayed(&PackageCollaboratorList::builder("seeded-dataset").build(), &exchange);
        // Only this action writes a time with a space in it, and it's read like any other.
        assert!(exchange.response.success()[0]["modified"].as_str().unwrap().contains(' '));
        assert_whole(&collaborators, exchange.response.success());
        assert_eq!(collaborators[0].capacity, Capacity::Editor);
    }
    for exchange in exchanges("package_collaborator_list.capacity") {
        let list = PackageCollaboratorList::builder("seeded-dataset").capacity(Capacity::Member).build();
        assert_eq!(replayed(&list, &exchange), []);
    }
}

#[test]
fn package_collaborator_list_for_user_lists_the_datasets_of_a_user() {
    for exchange in exchanges("package_collaborator_list_for_user") {
        let list = PackageCollaboratorListForUser::builder("collaborator").capacity(Capacity::Editor).build();
        let collaborations = replayed(&list, &exchange);
        assert_whole(&collaborations, exchange.response.success());
        assert_eq!(collaborations.len(), 1);
    }
}

#[test]
fn a_collaborator_is_added_and_removed() {
    for exchange in exchanges("package_collaborator_create") {
        let create = PackageCollaboratorCreate::builder("seeded-dataset", "outsider")
            .capacity(Capacity::Member)
            .build();
        let collaborator = replayed(&create, &exchange);
        assert_whole(&collaborator, exchange.response.success());
        assert_eq!(collaborator.capacity, Capacity::Member);
    }
    for exchange in exchanges("package_collaborator_delete") {
        replayed(&PackageCollaboratorDelete::builder("seeded-dataset", "outsider").build(), &exchange);
    }
}
