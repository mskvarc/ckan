//! What groups and organizations have in common, on every test site.

/// Generates the tests for what both kinds have, in a separate module for each.
macro_rules! tests_of_both_kinds {
    ($kinds:ident, $kind:literal, $type_setter:ident, $draft:ident, $changes:ident) => {
        mod $kinds {
            use crate::{
                people::{image, image_stream, newcomer, pixel, shown},
                site::{admin, sites, unused_id, unused_name},
            };
            use ckan::{
                client::ClientError,
                http::{ActionErrorKind, SiteProfile, Unsupported},
                model::{Capacity, Change, Extra, GroupField, GroupOrder, IncompleteRecord, MemberDraft, Members, OtherFields, State, User, $changes, $draft},
            };
            use mediatype::{MediaType, names};
            use std::{
                collections::{BTreeMap, BTreeSet},
                iter,
            };

            /// A parent that exists on every site.
            const PARENT: &str = concat!("seeded-parent-", $kind);

            fn draft(name: &str) -> $draft {
                $draft::builder()
                    .name(name)
                    .title("First")
                    .description("Invented.")
                    .groups([PARENT])
                    .extras([("region", "north")])
                    .build()
                    .unwrap()
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn one_is_created_and_shown() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let name = unused_name("created");
                    let created = records
                        .create(&draft(&name))
                        .users([("org-editor", Capacity::Editor)])
                        .send()
                        .await
                        .unwrap();
                    assert_eq!((created.name.as_str(), created.title.as_deref()), (&*name, Some("First")));
                    assert_eq!(created.groups.unwrap()[0].name.as_str(), PARENT);

                    let shown = records.show(&created.id).send().await.unwrap();
                    assert_eq!((shown.id, shown.created, shown.extras), (created.id, created.created, created.extras));
                    let users = shown
                        .users
                        .unwrap()
                        .into_iter()
                        .map(|user| (user.name.to_string(), user.capacity.unwrap()));
                    let expected = [("org-editor".to_owned(), Capacity::Editor), ("site-admin".to_owned(), Capacity::Admin)];
                    let mut users: Vec<_> = users.collect();
                    users.sort_by(|(first, _), (second, _)| first.cmp(second));
                    assert_eq!(users, expected);
                    let missing = records.show(unused_name("missing")).send().await.unwrap_err();
                    assert_eq!(missing.kind(), Some(&ActionErrorKind::NotFound));
                    records.purge(&*name).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn each_part_is_shown_or_left_out_as_the_call_says() {
                for site in sites() {
                    let client = admin(&site).await;
                    let name = concat!("seeded-", $kind);
                    let bare = client
                        .$kinds()
                        .show(name)
                        .without_dataset_count()
                        .without_extras()
                        .without_users()
                        .without_groups()
                        .without_followers()
                        .send()
                        .await
                        .unwrap();
                    assert_eq!((bare.package_count, bare.extras, bare.num_followers), (None, None, Some(0)));
                    assert!(bare.users.is_none() && bare.groups.is_none() && bare.packages.is_none());
                    let whole = client
                        .$kinds()
                        .show(name)
                        .include_datasets()
                        .include_dataset_count()
                        .include_extras()
                        .include_users()
                        .include_groups()
                        .include_followers()
                        .send()
                        .await
                        .unwrap();
                    assert!(whole.package_count.unwrap() > 0 && !whole.packages.unwrap().is_empty());
                    assert!(whole.num_followers.unwrap() > 0 && !whole.users.unwrap().is_empty());
                    assert_eq!((whole.extras.unwrap().len(), whole.groups.unwrap().len()), (1, 1));

                    // 2.10 would ignore this one, so the client doesn't send it there.
                    let counted = client.$kinds().show(name).include_member_count().send().await;
                    if site.release.name == "2.10" {
                        assert!(matches!(counted, Err(ClientError::Unsupported(_))));
                    } else {
                        let counted = counted.unwrap();
                        assert_eq!(counted.member_count, Some(counted.users.unwrap().len() as u64));
                    }
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn a_list_is_narrowed_and_sorted() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let label = unused_name("listed");
                    for (part, title) in [("a", "Zebra"), ("b", "Yak")] {
                        let draft = $draft::builder().name(format!("{label}-{part}")).title(title).build().unwrap();
                        records.create(&draft).$type_setter("tested").send().await.unwrap();
                    }
                    let list = || records.list().$type_setter("tested").q(&*label);
                    let names = async |order| -> Vec<char> {
                        let names = list().sort(order).send().await.unwrap();
                        names.iter().map(|name| name.as_str().chars().last().unwrap()).collect()
                    };
                    assert_eq!(names(GroupOrder::ascending(GroupField::Title)).await, ['b', 'a']);
                    assert_eq!(names(GroupOrder::ascending(GroupField::Name)).await, ['a', 'b']);
                    assert_eq!(names(GroupOrder::descending(GroupField::Name)).await, ['b', 'a']);
                    // When a list is sorted by the number of datasets, a record without any isn't in it.
                    assert_eq!(names(GroupOrder::descending(GroupField::PackageCount)).await, [] as [char; 0]);
                    let first = format!("{label}-a");
                    assert_eq!(
                        records.list().$type_setter("tested").$kinds([&*first]).send().await.unwrap()[0].as_str(),
                        first
                    );
                    assert_eq!(records.list().$kinds([&*first]).send().await.unwrap(), []);
                    for part in ["a", "b"] {
                        records.purge(format!("{label}-{part}")).send().await.unwrap();
                    }
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn a_list_with_all_fields_has_what_the_call_asks_for() {
                for site in sites() {
                    let client = admin(&site).await;
                    let list = || client.$kinds().list_all_fields().$kinds([concat!("seeded-", $kind)]);
                    let plain = &list().send().await.unwrap()[0];
                    assert!(plain.package_count.is_some() && plain.users.is_none() && plain.groups.is_none() && plain.extras.is_none());
                    let whole = list()
                        .without_dataset_count()
                        .include_extras()
                        .include_groups()
                        .include_users()
                        .send()
                        .await
                        .unwrap();
                    assert!(whole[0].package_count.is_none() && !whole[0].users.as_ref().unwrap().is_empty());
                    assert_eq!((whole[0].extras.as_ref().unwrap().len(), whole[0].groups.as_ref().unwrap().len()), (1, 1));
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn the_pages_of_a_list_have_every_one_once_when_the_site_lowers_the_limit() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let label = unused_name("paged");
                    let names: BTreeSet<String> = (0..27).map(|index| format!("{label}-{index}")).collect();
                    for name in &names {
                        // They all have the same title, and that's what a site sorts by unless it's told otherwise.
                        let draft = $draft::builder().name(&**name).title("Same").build().unwrap();
                        records.create(&draft).$type_setter("paged").send().await.unwrap();
                    }
                    let listed = records
                        .list()
                        .$type_setter("paged")
                        .q(&*label)
                        .limit(4)
                        .pages()
                        .try_collect()
                        .await
                        .unwrap();
                    assert_eq!(listed.len(), names.len());
                    assert_eq!(listed.iter().map(ToString::to_string).collect::<BTreeSet<_>>(), names);

                    // A site returns at most 25 records.
                    let mut pages = records.list_all_fields().$type_setter("paged").q(&*label).limit(100).pages();
                    let mut sizes = Vec::new();
                    let mut found = BTreeSet::new();
                    while let Some(page) = pages.next().await {
                        let page = page.unwrap();
                        sizes.push(page.len());
                        found.extend(page.into_iter().map(|record| record.name.to_string()));
                    }
                    assert_eq!((sizes, found), (vec![25, 2, 0], names.clone()));
                    // Without a limit, it returns all of them at once.
                    assert_eq!(
                        records
                            .list_all_fields()
                            .$type_setter("paged")
                            .q(&*label)
                            .limit(0)
                            .send()
                            .await
                            .unwrap()
                            .len(),
                        27
                    );
                    for name in &names {
                        records.purge(&**name).send().await.unwrap();
                    }
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn one_is_suggested_for_a_part_of_its_name() {
                for site in sites() {
                    let suggested = site.anonymous().$kinds().autocomplete("seeded-par").limit(5).send().await.unwrap();
                    assert_eq!(suggested.iter().map(|one| one.name.as_str()).collect::<Vec<_>>(), [PARENT]);
                    assert!(suggested[0].title.is_some());
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn an_update_replaces_the_lists_and_keeps_the_rest() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let name = unused_name("updated");
                    records
                        .create(&draft(&name))
                        .users([("org-editor", Capacity::Editor)])
                        .send()
                        .await
                        .unwrap();
                    let current = records.show(&*name).include_users().send().await.unwrap();
                    let users = || {
                        current
                            .users
                            .iter()
                            .flatten()
                            .filter_map(|user| Some((&user.name, user.capacity.clone()?)))
                    };

                    let second = $draft::builder()
                        .name(&*name)
                        .title("Second")
                        .extras([("river", "Hron")])
                        .build()
                        .unwrap();
                    let updated = records.update(&*name, &second).users(users()).send().await.unwrap();
                    assert_eq!(
                        (updated.title.as_deref(), updated.description.as_deref()),
                        (Some("Second"), Some("Invented."))
                    );
                    assert_eq!((updated.users.unwrap().len(), updated.groups.unwrap().len()), (2, 0));
                    assert_eq!(
                        updated.extras.unwrap().iter().map(|extra| extra.key.as_str()).collect::<Vec<_>>(),
                        ["river"]
                    );

                    // Before 2.12, a draft without extra fields leaves them all as they are.
                    let bare = $draft::builder().name(&*name).build().unwrap();
                    let updated = records
                        .update(&*name, &bare)
                        .users([("org-admin", Capacity::Admin)])
                        .send()
                        .await
                        .unwrap();
                    assert_eq!(updated.extras.unwrap().is_empty(), site.release.name == "2.12");
                    let left: Vec<_> = updated.users.unwrap().into_iter().map(|user| user.name.to_string()).collect();
                    assert_eq!((left, updated.title.as_deref()), (vec!["org-admin".to_owned()], Some("Second")));
                    records.purge(&*name).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn one_that_goes_back_as_a_draft_with_changes_keeps_everything_else() {
                let roles = |users: Option<Vec<User>>| -> BTreeMap<String, Capacity> {
                    let users = users.unwrap().into_iter();
                    users.map(|user| (user.name.to_string(), user.capacity.unwrap())).collect()
                };
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let name = unused_name("returned");
                    let first = draft(&name);
                    let create = records.create(&first).users([("org-editor", Capacity::Editor)]);
                    create.image_upload(image("kept.png")).send().await.unwrap();
                    let mut before = records.show(&*name).send().await.unwrap();

                    let changes = $changes::builder().title("Second").description(Change::Clear).build().unwrap();
                    let second = $draft::try_from(before.clone()).unwrap().with(changes);
                    let users = before.users.iter().flatten();
                    let users = users.filter_map(|user| Some((&user.name, user.capacity.clone()?)));
                    records.update(&*name, &second).users(users).send().await.unwrap();

                    let mut after = records.show(&*name).send().await.unwrap();
                    assert_eq!(roles(after.users.take()), roles(before.users.take()));
                    before.title = Some("Second".to_owned());
                    before.display_name = Some("Second".to_owned());
                    before.description = Some(String::new());
                    assert_eq!(after, before, "{}", site.release.name);
                    assert_eq!(shown(&after.image_display_url.unwrap()).await, (200, pixel()));
                    records.purge(&*name).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn one_that_is_shown_without_a_part_makes_no_draft() {
                for site in sites() {
                    let everyone = site.anonymous();
                    let show = || everyone.$kinds().show(concat!("seeded-", $kind));
                    let without_groups = show().without_groups().send().await.unwrap();
                    assert_eq!($draft::try_from(without_groups).unwrap_err(), IncompleteRecord::Parents);
                    let without_extras = show().without_extras().send().await.unwrap();
                    assert_eq!($draft::try_from(without_extras).unwrap_err(), IncompleteRecord::Extras);
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn an_update_that_keeps_the_users_is_refused_by_the_client_before_2_12() {
                for site in sites() {
                    let client = admin(&site).await;
                    let name = unused_name("kept");
                    let first = draft(&name);
                    client
                        .$kinds()
                        .create(&first)
                        .users([("org-editor", Capacity::Editor)])
                        .send()
                        .await
                        .unwrap();
                    let keep = client.$kinds().update(&*name, &first).users(Members::Keep).send().await;
                    if site.release.name == "2.12" {
                        assert_eq!(keep.unwrap().users.unwrap().len(), 2);
                    } else {
                        assert!(
                            matches!(keep, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))),
                            "{keep:?}"
                        );
                    }
                    let unknown = client.with_profile(SiteProfile::unknown());
                    let keep = unknown.$kinds().update(&*name, &first).users(Members::Keep).send().await;
                    assert!(
                        matches!(keep, Err(ClientError::Unsupported(Unsupported::UnknownRelease { .. }))),
                        "{keep:?}"
                    );
                    assert_eq!(client.$kinds().show(&*name).send().await.unwrap().users.unwrap().len(), 2);
                    client.$kinds().purge(&*name).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn a_patch_changes_what_it_names_and_keeps_the_rest() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let name = unused_name("patched");
                    records
                        .create(&draft(&name))
                        .users([("org-editor", Capacity::Editor)])
                        .send()
                        .await
                        .unwrap();
                    let changes = $changes::builder().title("Second").description(Change::Clear).build().unwrap();
                    let patched = records.patch(&*name, &changes).send().await.unwrap();
                    assert_eq!((patched.title.as_deref(), patched.description.as_deref()), (Some("Second"), Some("")));
                    assert_eq!(
                        (patched.users.unwrap().len(), patched.groups.unwrap().len(), patched.extras.unwrap().len()),
                        (2, 1, 1)
                    );

                    let nothing = $changes::builder().build().unwrap();
                    let patched = records
                        .patch(&*name, &nothing)
                        .users([("org-member", Capacity::Member)])
                        .send()
                        .await
                        .unwrap();
                    assert_eq!(patched.users.unwrap()[0].capacity, Some(Capacity::Member));
                    let patched = records.patch(&*name, &nothing).users([] as [MemberDraft; 0]).send().await.unwrap();
                    assert_eq!(patched.users.unwrap(), []);
                    records.purge(&*name).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn one_is_created_with_an_id_and_every_field_and_gets_another_name() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let (name, other, id) = (unused_name("whole"), unused_name("whole-renamed"), unused_id());
                    let whole = $draft::builder()
                        .name(&*name)
                        .title("First")
                        .description("Invented.")
                        .image_url("https://example.org/a.png")
                        .approval_status("pending")
                        .state(State::Active)
                        .extras([("region", "north")])
                        .build()
                        .unwrap();
                    let created = records.create(&whole).id(&*id).send().await.unwrap();
                    assert_eq!((created.id.as_str(), created.state), (&*id, Some(State::Active)));
                    assert_eq!(
                        (created.image_url.as_deref(), created.approval_status.as_deref()),
                        (Some("https://example.org/a.png"), Some("pending"))
                    );

                    // CKAN fails because it looks for the children of a record that isn't there yet.
                    let refused = records.create(&draft(&other)).id(unused_id()).send().await.unwrap_err();
                    assert_eq!(refused.kind(), Some(&ActionErrorKind::Internal));

                    let changes = $changes::builder()
                        .name(&*other)
                        .approval_status("approved")
                        .groups([PARENT])
                        .build()
                        .unwrap();
                    let patched = records.patch(&*name, &changes).send().await.unwrap();
                    assert_eq!((patched.id.as_str(), patched.name.as_str()), (&*id, &*other));
                    assert_eq!(patched.approval_status.as_deref(), Some("approved"));
                    assert_eq!(patched.groups.unwrap()[0].name.as_str(), PARENT);
                    records.purge(&*other).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn the_last_further_field_goes_in_another_way_before_2_12() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let name = unused_name("extras");
                    records.create(&draft(&name)).send().await.unwrap();
                    let none = $changes::builder().extras([] as [Extra; 0]).build().unwrap();
                    let cleared = records.patch(&*name, &none).send().await;
                    if site.release.name == "2.12" {
                        assert_eq!(cleared.unwrap().extras, Some(Vec::new()));
                    } else {
                        assert!(matches!(cleared, Err(ClientError::Unsupported(_))), "{cleared:?}");
                        let mut extra = Extra::from(("region", ""));
                        extra.other = OtherFields::default().with("deleted", true);
                        let deleted = $changes::builder().extras([extra]).build().unwrap();
                        assert_eq!(records.patch(&*name, &deleted).send().await.unwrap().extras, Some(Vec::new()));
                    }
                    records.purge(&*name).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn an_image_is_uploaded_replaced_and_removed() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let name = unused_name("image");
                    let bare = $draft::builder().name(&*name).build().unwrap();
                    let created = records.create(&bare).image_upload(image("first.png")).send().await.unwrap();
                    assert!(created.image_url.unwrap().ends_with("first.png"));
                    assert_eq!(shown(&created.image_display_url.unwrap()).await, (200, pixel()));

                    let nobody = || iter::empty::<MemberDraft>();
                    let updated = records
                        .update(&*name, &bare)
                        .users(nobody())
                        .image_upload(image("second.png"))
                        .send()
                        .await
                        .unwrap();
                    assert!(updated.image_url.unwrap().ends_with("second.png"));
                    assert_eq!(shown(&updated.image_display_url.unwrap()).await, (200, pixel()));

                    let nothing = $changes::builder().build().unwrap();
                    let patched = records.patch(&*name, &nothing).send_streaming(image_stream("third.png")).await.unwrap();
                    assert!(patched.image_url.unwrap().ends_with("third.png"));
                    assert_eq!(shown(&patched.image_display_url.unwrap()).await, (200, pixel()));

                    // 2.10 and 2.11 look at the media type, while 2.12 looks at the content.
                    let untyped = image("fourth.png").with_media_type(&MediaType::new(names::APPLICATION, names::OCTET_STREAM));
                    let refused = records.patch(&*name, &nothing).image_upload(untyped).send().await;
                    assert_eq!(refused.is_err(), site.release.name != "2.12", "{refused:?}");

                    let removed = $changes::builder().image_url(Change::Clear).build().unwrap();
                    let patched = records.patch(&*name, &removed).send().await.unwrap();
                    assert_eq!((patched.image_url.as_deref(), patched.image_display_url.as_deref()), (Some(""), Some("")));
                    records.purge(&*name).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn a_user_gets_a_role_and_another_and_none() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let name = unused_name("members");
                    let created = records.create(&$draft::builder().name(&*name).build().unwrap()).send().await.unwrap();
                    let (user, of_user) = newcomer(&client, "member").await;
                    for role in [Capacity::Member, Capacity::Editor, Capacity::Admin] {
                        let membership = records.member_create(&*name, &user.name).role(role.clone()).send().await.unwrap();
                        assert_eq!((membership.group_id, membership.table_id), (created.id.clone(), user.id.clone()));
                        assert_eq!((membership.capacity, membership.state), (role, State::Active));
                    }
                    // An admin is allowed to change the record.
                    let changes = $changes::builder().title("By the admin").build().unwrap();
                    of_user.$kinds().patch(&*name, &changes).send().await.unwrap();
                    let refused = records.member_create(&*name, &user.name).role(Capacity::Public).send().await.unwrap_err();
                    assert!(refused.kind().unwrap().is_validation());

                    records.member_delete(&*name, &user.name).send().await.unwrap();
                    let refused = of_user.$kinds().patch(&*name, &changes).send().await.unwrap_err();
                    assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
                    // This succeeds for a user without a role, but fails for a record that doesn't exist.
                    records.member_delete(&*name, &user.name).send().await.unwrap();
                    let missing = records.member_delete(unused_name("missing"), &user.name).send().await.unwrap_err();
                    assert_eq!(missing.kind(), Some(&ActionErrorKind::Internal));
                    records.purge(&*name).send().await.unwrap();
                    client.users().delete(&user.id).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn one_that_is_deleted_by_its_name_keeps_its_users_and_by_its_id_loses_them() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let name = unused_name("deleted");
                    let created = records
                        .create(&draft(&name))
                        .users([("org-editor", Capacity::Editor)])
                        .send()
                        .await
                        .unwrap();
                    let back = $changes::builder().state(State::Active).build().unwrap();
                    for (named, users) in [(&*name, 2), (created.id.as_str(), 0)] {
                        records.delete(named).send().await.unwrap();
                        assert_eq!(records.show(&*name).send().await.unwrap().state, Some(State::Deleted));
                        assert_eq!(records.list().$kinds([&*name]).send().await.unwrap(), []);
                        let refused = site.anonymous().$kinds().show(&*name).send().await.unwrap_err();
                        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
                        let back = records.patch(&*name, &back).send().await.unwrap();
                        assert_eq!((back.state, back.users.unwrap().len()), (Some(State::Active), users), "{named}");
                    }
                    records.purge(&*name).send().await.unwrap();
                }
            }

            #[tokio::test]
            #[ignore = "needs the test sites"]
            async fn one_that_is_purged_is_gone() {
                for site in sites() {
                    let client = admin(&site).await;
                    let records = client.$kinds();
                    let name = unused_name("purged");
                    records.create(&draft(&name)).send().await.unwrap();
                    let refused = site.client("org-editor").$kinds().purge(&*name).send().await.unwrap_err();
                    assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
                    records.purge(&*name).send().await.unwrap();
                    assert_eq!(records.show(&*name).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
                    assert_eq!(records.purge(&*name).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
                }
            }
        }
    };
}

tests_of_both_kinds!(groups, "group", group_type, GroupDraft, GroupChanges);
tests_of_both_kinds!(organizations, "organization", organization_type, OrganizationDraft, OrganizationChanges);
