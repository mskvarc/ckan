//! Operations on groups and organizations, which CKAN answers the same way.

use crate::replay::{assert_whole, exchanges, read, replayed, sent};
use ckan::{
    http::{
        ActionErrorKind,
        operation::{
            GroupCreate,
            GroupDelete,
            GroupListAuthz,
            GroupPackageShow,
            GroupPatch,
            GroupPurge,
            GroupUpdate,
            OrganizationDelete,
            OrganizationListForUser,
            OrganizationPurge,
            PackagePatch,
        },
    },
    model::{Capacity, DatasetChanges, GroupChanges, GroupDataset, GroupDraft, Permission},
};
use serde_json::json;

/// Generates the tests for the operations that both kinds have, in a separate module for each.
macro_rules! tests_of_both_kinds {
    (
        $kinds:ident, $kind:literal, $type_field:ident, $list:ident, $list_all_fields:ident, $show:ident, $autocomplete:ident, $create:ident, $update:ident,
        $patch:ident, $delete:ident, $purge:ident, $member_create:ident, $member_delete:ident, $draft:ident, $changes:ident
    ) => {
        mod $kinds {
            use crate::{
                operations::profile,
                recorded::Exchange,
                release::supported,
                replay::{assert_whole, assert_whole_but_for_nulls, assert_within, exchanges, image, read, replayed, sent},
            };
            use ckan::{
                http::{
                    ActionErrorKind,
                    SiteProfile,
                    Unsupported,
                    operation::{
                        Operation,
                        Requirement,
                        $autocomplete,
                        $create,
                        $delete,
                        $list,
                        $list_all_fields,
                        $member_create,
                        $member_delete,
                        $patch,
                        $purge,
                        $show,
                        $update,
                    },
                },
                model::{
                    $changes,
                    $draft,
                    Capacity,
                    Change,
                    Extra,
                    GroupField,
                    GroupOrder,
                    IncompleteRecord,
                    MemberDraft,
                    MemberType,
                    Members,
                    OtherFields,
                    State,
                },
            };
            use serde_json::json;

            /// The draft the recorded calls send.
            fn draft(title: &str) -> $draft {
                $draft::builder()
                    .name(concat!("recorded-", $kind))
                    .title(title)
                    .description("Invented.")
                    .image_url("https://example.org/logo.png")
                    .groups([concat!("seeded-parent-", $kind)])
                    .extras([("region", "south")])
                    .build()
                    .unwrap()
            }

            #[test]
            fn a_list_returns_names() {
                for exchange in exchanges(concat!($kind, "_list")) {
                    let list = $list::builder().limit(5).offset(0).sort(GroupOrder::ascending(GroupField::Name));
                    let names = replayed(&list.build(), &exchange);
                    assert_whole(&names, exchange.response.success());
                    assert!(names.iter().any(|name| name.as_str().contains($kind)));
                }
            }

            #[test]
            fn a_list_with_all_fields_returns_records() {
                for exchange in exchanges(concat!($kind, "_list.full")) {
                    let list = $list_all_fields::builder()
                        .$kinds([concat!("seeded-", $kind)])
                        .include_dataset_count()
                        .include_extras()
                        .include_users()
                        .include_groups();
                    let records = replayed(&list.build(), &exchange);
                    assert_whole(&records, exchange.response.success());
                    let [record] = records.as_slice() else { panic!("{records:?}") };
                    assert_eq!((record.display_name.as_deref().unwrap(), record.num_followers), (record.title.as_deref().unwrap(), Some(0)));
                    assert_eq!(record.groups.as_ref().unwrap()[0].name.as_str(), concat!("seeded-parent-", $kind));
                }
            }

            #[test]
            fn a_record_is_shown_with_what_ckan_returns_unasked() {
                for exchange in exchanges(concat!($kind, "_show")) {
                    let shown = replayed(&$show::builder(concat!("seeded-", $kind)).build(), &exchange);
                    assert_whole(&shown, exchange.response.success());
                    assert_eq!((shown.name.as_str(), shown.$type_field.as_str()), (concat!("seeded-", $kind), $kind));
                    assert_eq!((&shown.state, shown.is_organization), (&Some(State::Active), $kind == "organization"));
                    assert_eq!(shown.extras.unwrap()[0].key, "region");
                    assert!(shown.users.unwrap().iter().all(|user| user.capacity.is_some()));
                    assert_eq!((shown.packages, shown.member_count, shown.num_followers), (None, None, Some(1)));
                    // Before 2.12 a group has a list of tags, which is always empty.
                    let others: Vec<&str> = shown.other.names().collect();
                    assert_eq!(others, if exchange.release == "2.12" { vec![] } else { vec!["tags"] });
                }
            }

            #[test]
            fn a_draft_of_a_record_has_what_a_client_can_set_of_it_and_nothing_else() {
                for exchange in exchanges(concat!($kind, "_show")) {
                    let recorded = exchange.response.success();
                    let shown = replayed(&$show::builder(concat!("seeded-", $kind)).build(), &exchange);
                    let draft = serde_json::to_value($draft::try_from(shown).unwrap()).unwrap();
                    assert_within(&draft, recorded);
                    let fields: Vec<&str> = draft.as_object().unwrap().keys().map(String::as_str).collect();
                    let known = ["name", "title", "description", "image_url", "approval_status", "state", "groups", "extras"];
                    // Before 2.12 a group has a list of tags, which is always empty.
                    let others: &[&str] = if exchange.release == "2.12" { &[] } else { &["tags"] };
                    assert_eq!(fields, [&known[..], others].concat());
                    assert_eq!(draft["groups"], json!([{ "name": concat!("seeded-parent-", $kind) }]));
                    // Before 2.12 an extra has an id, and 2.12 refuses one from anyone but a sysadmin.
                    assert_eq!(draft["extras"], json!([{ "key": "region", "value": "north" }]));
                }
            }

            #[test]
            fn a_record_that_came_without_a_list_makes_no_draft() {
                for exchange in exchanges(concat!($kind, "_show")) {
                    let show = $show::builder(concat!("seeded-", $kind)).build();
                    let mut without_parents = replayed(&show, &exchange);
                    without_parents.groups = None;
                    assert_eq!($draft::try_from(without_parents), Err(IncompleteRecord::Parents));
                    let mut without_extras = replayed(&show, &exchange);
                    without_extras.extras = None;
                    assert_eq!($draft::try_from(without_extras), Err(IncompleteRecord::Extras));
                }
            }

            #[test]
            fn a_record_is_shown_with_what_the_call_asks_for() {
                for exchange in exchanges(concat!($kind, "_show.options")) {
                    let show = $show::builder(concat!("seeded-", $kind))
                        .include_datasets()
                        .include_followers()
                        .include_dataset_count()
                        .include_extras()
                        .include_users()
                        .include_groups();
                    let shown = replayed(&show.build(), &exchange);
                    let recorded = exchange.response.success();
                    // A dataset has members that are `null`, and the crate leaves those out.
                    assert_whole_but_for_nulls(&shown, recorded);
                    let datasets = shown.packages.as_ref().unwrap();
                    assert!(!datasets.is_empty());
                    // 2.10 leaves out a dataset's lists when they aren't empty.
                    let is_whole = exchange.release != "2.10";
                    for (dataset, recorded) in datasets.iter().zip(recorded["packages"].as_array().unwrap()) {
                        let came = [
                            ("resources", dataset.resources.is_some()),
                            ("tags", dataset.tags.is_some()),
                            ("groups", dataset.groups.is_some()),
                            ("extras", dataset.extras.is_some()),
                            ("relationships_as_subject", dataset.relationships_as_subject.is_some()),
                            ("relationships_as_object", dataset.relationships_as_object.is_some()),
                        ];
                        for (list, is_there) in came {
                            assert_eq!(is_there, recorded.get(list).is_some(), "{list}");
                        }
                        let has_resources = dataset.num_resources != 0;
                        let resources = dataset.resources.as_ref().map(|resources| resources.len() as u64);
                        let expected = if is_whole || !has_resources { Some(dataset.num_resources) } else { None };
                        assert_eq!(resources, expected, "{}", exchange.release);
                    }
                    let left_out = datasets.iter().any(|dataset| dataset.resources.is_none() || dataset.extras.is_none());
                    assert_eq!(left_out, !is_whole, "{}", exchange.release);
                }
                for exchange in exchanges(concat!($kind, "_show.member-count")) {
                    let show = $show::builder(concat!("seeded-", $kind)).include_member_count().build();
                    if exchange.release == "2.10" {
                        // 2.10 ignores the argument, so the client doesn't send it there.
                        assert_eq!(read(&show, &exchange).unwrap().result.member_count, None);
                        continue;
                    }
                    let shown = replayed(&show, &exchange);
                    assert_eq!(shown.member_count, Some(shown.users.unwrap().len() as u64));
                }
            }

            #[test]
            fn a_flag_that_ckan_takes_as_turned_on_can_be_turned_off_or_come_from_a_variable() {
                let show = $show::builder("a").without_users().without_groups().without_followers();
                assert_eq!(
                    serde_json::to_value(show.without_extras().without_dataset_count().build()).unwrap(),
                    json!({
                        "id": "a", "include_users": false, "include_groups": false, "include_followers": false, "include_extras": false,
                        "include_dataset_count": false
                    })
                );
                let show = |users| $show::builder("a").maybe_include_users(users).build();
                assert_eq!(serde_json::to_value(show(Some(true))).unwrap(), json!({ "id": "a", "include_users": true }));
                assert_eq!(serde_json::to_value(show(None)).unwrap(), json!({ "id": "a" }));
            }

            #[test]
            fn a_suggestion_has_an_id_a_name_and_a_title() {
                for exchange in exchanges(concat!($kind, "_autocomplete")) {
                    let suggested = replayed(&$autocomplete::builder("seeded").limit(3).build(), &exchange);
                    assert_whole(&suggested, exchange.response.success());
                    assert_eq!(suggested.len(), 2);
                }
            }

            #[test]
            fn a_record_is_created() {
                for exchange in exchanges(concat!($kind, "_create")) {
                    let draft = draft("Recorded");
                    let create = $create::builder(&draft).users([("org-editor", Capacity::Editor)]).build();
                    let created = replayed(&create, &exchange);
                    assert_whole(&created, exchange.response.success());
                    // You're an admin of whatever you create.
                    let mut roles: Vec<_> = created.users.unwrap().into_iter().map(|user| (user.name.to_string(), user.capacity.unwrap())).collect();
                    roles.sort_by(|(first, _), (second, _)| first.cmp(second));
                    assert_eq!(
                        roles,
                        [("org-editor".to_owned(), Capacity::Editor), ("site-admin".to_owned(), Capacity::Admin)]
                    );
                }
                for exchange in exchanges(concat!($kind, "_create.id")) {
                    let draft = $draft::builder().name(sent(&exchange, "/body/name")).build().unwrap();
                    let id = sent(&exchange, "/body/id");
                    let create = $create::builder(&draft).id(id).build();
                    assert_eq!(read(&create, &exchange).unwrap().result.id.as_str(), id);
                }
            }

            #[test]
            fn a_record_is_created_with_an_image() {
                for mut exchange in exchanges(concat!($kind, "_create.upload")) {
                    // A form can't say that a list is empty, but the crate always says it.
                    exchange.request["form"]["groups"] = json!([]);
                    exchange.request["form"]["extras"] = json!([]);
                    let draft = $draft::builder().name(sent(&exchange, "/form/name")).build().unwrap();
                    let created = replayed(&$create::builder(&draft).image_upload(image()).build(), &exchange);
                    let [stored, shown] = [created.image_url.unwrap(), created.image_display_url.unwrap()];
                    assert!(stored.ends_with("logo.png") && shown.ends_with(&stored), "{stored} {shown}");
                }
            }

            #[test]
            fn an_image_takes_the_place_of_another() {
                for mut exchange in exchanges(concat!($kind, "_update.upload")) {
                    // The recorder says nothing about the lists, but the crate has to.
                    for list in ["groups", "extras", "users"] {
                        exchange.request["form"][list] = json!([]);
                    }
                    let draft = $draft::builder().name(sent(&exchange, "/form/name")).build().unwrap();
                    let update = $update::builder(sent(&exchange, "/form/id"), &draft).users([] as [MemberDraft; 0]);
                    assert!(replayed(&update.image_upload(image()).build(), &exchange).image_url.unwrap().ends_with("logo.png"));
                }
                for exchange in exchanges(concat!($kind, "_patch.upload")) {
                    let changes = $changes::builder().build().unwrap();
                    let patch = $patch::builder(sent(&exchange, "/form/id"), &changes).image_upload(image()).build();
                    assert!(replayed(&patch, &exchange).image_url.unwrap().ends_with("logo.png"));
                }
            }

            #[test]
            fn an_update_says_what_becomes_of_the_users() {
                for exchange in exchanges(concat!($kind, "_update")) {
                    let draft = draft("Updated");
                    let update = $update::builder(sent(&exchange, "/body/id"), &draft).users([("org-editor", Capacity::Editor)]);
                    let updated = replayed(&update.build(), &exchange);
                    assert_whole(&updated, exchange.response.success());
                    // The answer to an update has the datasets, and says more about a parent than the other answers do.
                    let parent = &updated.groups.unwrap()[0];
                    assert_eq!((updated.title.as_deref(), updated.packages), (Some("Updated"), Some(Vec::new())));
                    assert_eq!(parent.display_name.as_deref().unwrap().split(' ').next(), Some("Seeded"));
                    assert!(parent.other.is_empty());
                }
            }

            #[test]
            fn an_update_that_leaves_the_lists_out_loses_the_users_before_2_12() {
                let kept = $draft::builder().name(concat!("recorded-", $kind, "-lists")).build().unwrap();
                for exchange in exchanges(concat!($kind, "_update.without-lists")) {
                    let update = $update::builder(sent(&exchange, "/body/id"), &kept).users(Members::Keep).build();
                    assert_eq!(serde_json::to_value(&update).unwrap().get("users"), None);
                    let updated = read(&update, &exchange).unwrap().result;
                    let counts = (updated.users.unwrap().len(), updated.groups.unwrap().len(), updated.extras.unwrap().len());
                    assert_eq!(counts, if exchange.release == "2.12" { (1, 1, 0) } else { (0, 0, 1) });
                    assert_eq!(updated.title.as_deref(), Some("Recorded"));
                }
            }

            #[test]
            fn what_an_older_release_would_misread_is_sent_only_to_one_that_is_known_to_be_new_enough() {
                let kept = $draft::builder().name("ab").build().unwrap();
                let none = $changes::builder().extras([] as [Extra; 0]).build().unwrap();
                let update = $update::builder("ab", &kept).users(Members::Keep).build();
                let patch = $patch::builder("ab", &none).build();
                for (requirement, argument) in [(update.requirement(), "users"), (patch.requirement(), "extras")] {
                    let checked: Vec<_> = supported().iter().map(|release| profile(release).check(&requirement).is_ok()).collect();
                    assert_eq!(checked, [false, false, true], "{argument}");
                    let refused = SiteProfile::unknown().check(&requirement).unwrap_err();
                    assert!(matches!(refused, Unsupported::UnknownRelease { .. }) && refused.to_string().contains(argument), "{refused}");
                }
                // The other choice needs nothing from the site.
                let some = $changes::builder().extras([("region", "north")]).build().unwrap();
                let update = $update::builder("ab", &kept).users([] as [MemberDraft; 0]).build();
                for requirement in [update.requirement(), $patch::builder("ab", &some).build().requirement()] {
                    assert_eq!(requirement, Requirement::any());
                }
            }

            #[test]
            fn a_patch_changes_single_fields() {
                for exchange in exchanges(concat!($kind, "_patch")) {
                    let changes = $changes::builder().description("Patched.").build().unwrap();
                    let patched = replayed(&$patch::builder(sent(&exchange, "/body/id"), &changes).build(), &exchange);
                    assert_whole(&patched, exchange.response.success());
                    assert_eq!((patched.title.as_deref(), patched.description.as_deref()), (Some("Updated"), Some("Patched.")));
                }
                for exchange in exchanges(concat!($kind, "_patch.empty-image")) {
                    let changes = $changes::builder().image_url(Change::Clear).build().unwrap();
                    let patched = replayed(&$patch::builder(sent(&exchange, "/body/id"), &changes).build(), &exchange);
                    assert_eq!((patched.image_url.as_deref(), patched.image_display_url.as_deref()), (Some(""), Some("")));
                }
            }

            #[test]
            fn a_patch_takes_the_further_fields_away_in_another_way_before_2_12() {
                fn left(exchange: &Exchange, changes: &$changes) -> usize {
                    let patch = $patch::builder(sent(exchange, "/body/id"), changes).build();
                    replayed(&patch, exchange).extras.unwrap().len()
                }
                let none = $changes::builder().extras([] as [Extra; 0]).build().unwrap();
                for exchange in exchanges(concat!($kind, "_patch.no-extras")) {
                    if exchange.release == "2.12" {
                        assert_eq!(left(&exchange, &none), 0);
                    } else {
                        // The client doesn't send this to a site that ignores it.
                        let patch = $patch::builder("a", &none).build();
                        assert_eq!(read(&patch, &exchange).unwrap().result.extras.unwrap().len(), 1);
                    }
                }
                let mut deleted = Extra::from(("region", ""));
                deleted.other = OtherFields::default().with("deleted", true);
                let deleted = $changes::builder().extras([deleted]).build().unwrap();
                for exchange in exchanges(concat!($kind, "_patch.deleted-extra")) {
                    assert_eq!(left(&exchange, &deleted), usize::from(exchange.release == "2.12"));
                }
            }

            #[test]
            fn a_record_is_deleted_and_purged() {
                for exchange in exchanges(concat!($kind, "_delete")) {
                    replayed(&$delete::builder(sent(&exchange, "/body/id")).build(), &exchange);
                }
                for exchange in exchanges(concat!($kind, "_purge")) {
                    replayed(&$purge::builder(sent(&exchange, "/body/id")).build(), &exchange);
                }
            }

            #[test]
            fn the_users_of_a_deleted_record_depend_on_how_the_call_named_it() {
                for (case, users) in [("after-delete-by-id", 0), ("after-delete-by-name", 2)] {
                    for exchange in exchanges(&format!("{}_show.{case}", $kind)) {
                        let shown = replayed(&$show::builder(sent(&exchange, "/body/id")).build(), &exchange);
                        assert_eq!((shown.state, shown.users.unwrap().len()), (Some(State::Deleted), users), "{case}");
                    }
                }
            }

            #[test]
            fn a_user_gets_a_role_and_loses_it() {
                for exchange in exchanges(concat!($kind, "_member_create")) {
                    let id = sent(&exchange, "/body/id");
                    let membership = replayed(&$member_create::builder(id, "org-member").role(Capacity::Member).build(), &exchange);
                    assert_whole(&membership, exchange.response.success());
                    assert_eq!((membership.table_name, membership.capacity), (MemberType::User, Capacity::Member));
                    assert_eq!((membership.group_id.as_str(), membership.state), (id, State::Active));
                }
                for exchange in exchanges(concat!($kind, "_member_delete")) {
                    replayed(&$member_delete::builder(sent(&exchange, "/body/id"), "org-member").build(), &exchange);
                }
            }

            #[test]
            fn an_old_database_leaves_fields_empty() {
                let name = concat!("recorded-old-", $kind, "-shown");
                for exchange in exchanges(concat!($kind, "_show.old-database")) {
                    let shown = replayed(&$show::builder(name).build(), &exchange);
                    assert_eq!((&shown.title, &shown.description, &shown.image_url, &shown.approval_status), (&None, &None, &None, &None));
                    assert_eq!((shown.created, shown.display_name.as_deref(), shown.state), (None, Some(name), Some(State::Active)));
                }
                for exchange in exchanges(concat!($kind, "_list.old-database")) {
                    let list = $list_all_fields::builder().$kinds([name]).build();
                    assert_eq!(replayed(&list, &exchange)[0].created, None);
                }
                for exchange in exchanges(concat!($kind, "_patch.old-database")) {
                    let changes = $changes::builder().extras([("region", "north")]).build().unwrap();
                    let patched = replayed(&$patch::builder(name, &changes).build(), &exchange);
                    assert_eq!((patched.created, &patched.groups.unwrap()[0].created), (None, &None));
                }
                for exchange in exchanges(concat!($kind, "_show.old-database-without-state")) {
                    assert_eq!(replayed(&$show::builder(name).build(), &exchange).state, None);
                }
            }

            #[test]
            fn an_id_that_ckan_does_not_take_is_refused() {
                for name in [concat!($kind, "_create.id-no-uuid"), concat!($kind, "_create.id-by-user")] {
                    for exchange in exchanges(name) {
                        let draft = $draft::builder().name(sent(&exchange, "/body/name")).build().unwrap();
                        let created = read(&$create::builder(&draft).id(sent(&exchange, "/body/id")).build(), &exchange);
                        match exchange.release.as_str() {
                            "2.10" => assert_eq!(created.unwrap().result.id.as_str(), sent(&exchange, "/body/id")),
                            _ => {
                                let error = created.unwrap_err();
                                let ActionErrorKind::Validation(errors) = &error.action_error().unwrap().kind else {
                                    panic!("{error:?}")
                                };
                                assert_eq!(errors.of(["id"]).len(), 1);
                            }
                        }
                    }
                }
            }
        }
    };
}

tests_of_both_kinds! {
    groups, "group", group_type, GroupList, GroupListAllFields, GroupShow, GroupAutocomplete, GroupCreate, GroupUpdate, GroupPatch, GroupDelete, GroupPurge,
    GroupMemberCreate, GroupMemberDelete, GroupDraft, GroupChanges
}

tests_of_both_kinds! {
    organizations, "organization", organization_type, OrganizationList, OrganizationListAllFields, OrganizationShow, OrganizationAutocomplete,
    OrganizationCreate, OrganizationUpdate, OrganizationPatch, OrganizationDelete, OrganizationPurge, OrganizationMemberCreate, OrganizationMemberDelete,
    OrganizationDraft, OrganizationChanges
}

#[test]
fn group_list_authz_lists_the_groups_of_the_caller() {
    for exchange in exchanges("group_list_authz") {
        let groups = replayed(&GroupListAuthz::builder().build(), &exchange);
        assert_whole(&groups, exchange.response.success());
        // 2.10 always counts the datasets.
        assert!(groups.iter().all(|group| group.package_count.is_some() == (exchange.release == "2.10")));
    }
    for exchange in exchanges("group_list_authz.member") {
        let groups = replayed(&GroupListAuthz::builder().am_member().build(), &exchange);
        assert_eq!(groups[0].name.as_str(), "seeded-group");
    }
    for exchange in exchanges("group_list_authz.counts") {
        let list = GroupListAuthz::builder().include_dataset_count().include_member_count().build();
        if exchange.release != "2.10" {
            let groups = replayed(&list, &exchange);
            assert!(groups.iter().all(|group| group.package_count.is_some() && group.member_count.is_some()));
        }
    }
}

#[test]
fn group_package_show_returns_the_datasets_of_a_group() {
    for exchange in exchanges("group_package_show") {
        let datasets = replayed(&GroupPackageShow::builder("seeded-group").limit(5).build(), &exchange);
        assert_whole(&datasets, exchange.response.success());
        assert!(datasets.iter().any(|dataset| dataset.name.as_str() == "seeded-dataset"));
    }
}

#[test]
fn organization_list_for_user_has_the_role_of_the_user() {
    for exchange in exchanges("organization_list_for_user") {
        let list = OrganizationListForUser::builder().permission(Permission::CreateDataset).include_dataset_count();
        let organizations = replayed(&list.build(), &exchange);
        assert_whole(&organizations, exchange.response.success());
        let seeded = organizations.iter().find(|organization| organization.name.as_str() == "seeded-organization");
        assert_eq!(seeded.unwrap().capacity, Some(Capacity::Editor));
    }
    for exchange in exchanges("organization_list_for_user.another-user") {
        let list = OrganizationListForUser::builder().id("org-admin").permission(Permission::ManageGroup).build();
        assert_eq!(replayed(&list, &exchange)[0].capacity, Some(Capacity::Admin));
    }
    for exchange in exchanges("organization_list_for_user.member-count") {
        let list = OrganizationListForUser::builder().include_member_count().build();
        if exchange.release != "2.10" {
            assert!(replayed(&list, &exchange)[0].member_count.is_some());
        }
    }
    for exchange in exchanges("organization_list_for_user.old-database") {
        let organizations = replayed(&OrganizationListForUser::builder().permission(Permission::Read).build(), &exchange);
        assert_whole(&organizations, exchange.response.success());
        assert!(
            organizations
                .iter()
                .any(|organization| (&organization.title, organization.created) == (&None, None))
        );
    }
}

#[test]
fn the_datasets_of_a_group_are_named_under_id() {
    let draft = GroupDraft::builder().name("water").build().unwrap();
    let datasets = [GroupDataset::from("air-quality-2025")];
    let expected = json!([{ "id": "air-quality-2025" }]);
    let create = GroupCreate::builder(&draft).packages(datasets.clone()).build();
    assert_eq!(serde_json::to_value(create).unwrap()["packages"], expected);
    let update = GroupUpdate::builder("water", &draft)
        .users([("ada", Capacity::Admin)])
        .packages(datasets.clone())
        .build();
    assert_eq!(serde_json::to_value(update).unwrap()["packages"], expected);
    let changes = GroupChanges::builder().build().unwrap();
    let patch = GroupPatch::builder("water", &changes).packages(datasets).build();
    assert_eq!(serde_json::to_value(patch).unwrap(), json!({ "id": "water", "packages": expected }));
}

#[test]
fn the_actions_of_groups_remove_an_organization_that_its_own_would_keep() {
    for name in ["organization_delete.with-dataset", "organization_purge.with-dataset"] {
        for exchange in exchanges(name) {
            let error = if exchange.action.as_deref() == Some("organization_delete") {
                read(&OrganizationDelete::builder("a").build(), &exchange).unwrap_err()
            } else {
                read(&OrganizationPurge::builder("a").build(), &exchange).unwrap_err()
            };
            assert!(error.action_error().unwrap().kind.is_validation());
        }
    }
    for exchange in exchanges("group_delete.organization") {
        replayed(&GroupDelete::builder(sent(&exchange, "/body/id")).build(), &exchange);
    }
    for exchange in exchanges("group_purge.organization") {
        replayed(&GroupPurge::builder(sent(&exchange, "/body/id")).build(), &exchange);
    }
    // No patch can change a dataset whose organization was purged.
    let changes = DatasetChanges::builder().title("Changed").build().unwrap();
    for exchange in exchanges("package_patch.after-group-purge") {
        let error = read(&PackagePatch::builder("a", &changes).build(), &exchange).unwrap_err();
        let ActionErrorKind::Validation(errors) = &error.action_error().unwrap().kind else {
            panic!("{error:?}")
        };
        assert_eq!(errors.of(["owner_org"]).len(), 1);
    }
}
