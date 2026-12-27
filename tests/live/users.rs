//! Users and their API tokens, on every test site.

use crate::{
    datasets::ORGANIZATION,
    people::{PASSWORD, draft, image, image_stream, newcomer, pixel, shown},
    site::{admin, sites, unused_id, unused_name},
};
use ckan::{
    client::ClientError,
    http::{ActionErrorKind, SiteProfile, Unsupported},
    model::{
        ActivityEmails,
        Capacity,
        Change,
        OtherFields,
        RecordId,
        SecretToken,
        State,
        SysadminRights,
        UserChanges,
        UserDraft,
        UserName,
        UserOrder,
        UserSuggestion,
    },
};
use std::time::Duration;

/// A draft that sets every field of a user.
fn whole(name: &str) -> UserDraft {
    let extras = OtherFields::default().with("tests", OtherFields::default().with("kept", true));
    UserDraft::builder()
        .name(name)
        .email(format!("{name}@example.org"))
        .fullname("Nina Newcomer")
        .about("Invented.")
        .image_url("https://example.org/nina.png")
        .activity_streams_email_notifications(ActivityEmails::On)
        .state(State::Active)
        .sysadmin(SysadminRights::Granted)
        .plugin_extras(extras)
        .build()
        .unwrap()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn users_are_listed_with_what_the_caller_may_see() {
    for site in sites() {
        let client = admin(&site).await;
        let users = client.users().list().q("org-").order_by(UserOrder::Name).send().await.unwrap();
        let editor = users.iter().find(|user| user.name.as_str() == "org-editor").unwrap();
        assert_eq!(
            (editor.email.as_deref(), editor.display_name.as_str()),
            (Some("org-editor@example.org"), "Edgar Editor")
        );
        let seen = site.anonymous().users().list().q("org-editor").send().await.unwrap();
        assert_eq!((seen[0].name.as_str(), &seen[0].email), ("org-editor", &None));

        let found = client.users().list().email("org-editor@example.org").send().await.unwrap();
        assert_eq!(found.len(), 1);
        let refused = site
            .client("org-editor")
            .users()
            .list()
            .email("org-admin@example.org")
            .send()
            .await
            .unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_names_of_users_are_listed_in_every_order_but_one() {
    for site in sites() {
        let users = site.anonymous();
        let list = |order| users.users().list_names().order_by(order).send();
        for order in [
            UserOrder::Id,
            UserOrder::Name,
            UserOrder::Fullname,
            UserOrder::DisplayName,
            UserOrder::Created,
            UserOrder::About,
            UserOrder::Sysadmin,
        ] {
            let names = list(order).await.unwrap();
            assert!(names.iter().any(|name| name.as_str() == "org-editor"), "{order:?}");
        }
        let error = list(UserOrder::NumberCreatedPackages).await.unwrap_err();
        assert_eq!(error.kind(), Some(&ActionErrorKind::Internal));
        users.users().list().order_by(UserOrder::NumberCreatedPackages).send().await.unwrap();
        // The user the site acts as is left out, unless the call asks for it.
        let own = format!("site-{}", site.release.name.replace('.', "-"));
        let has_own = async |names: Vec<UserName>| names.iter().any(|name| name.as_str() == own);
        assert!(!has_own(users.users().list_names().send().await.unwrap()).await);
        assert!(has_own(users.users().list_names().include_site_user().send().await.unwrap()).await);
        let listed = users.users().list().include_site_user().send().await.unwrap();
        assert!(listed.iter().any(|user| user.name.as_str() == own));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_name_of_a_user_is_found_by_a_part_of_it_or_by_the_address() {
    for site in sites() {
        let client = admin(&site).await;
        let by_text = client.users().list_names().q("ORG-EDIT").send().await.unwrap();
        let by_address = client.users().list_names().email("org-editor@example.org").send().await.unwrap();
        for found in [by_text, by_address] {
            assert_eq!(found.iter().map(UserName::as_str).collect::<Vec<_>>(), ["org-editor"]);
        }
        let refused = site.anonymous().users().list_names().email("org-editor@example.org").send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_user_is_shown_with_what_the_call_asks_for() {
    for site in sites() {
        let client = admin(&site).await;
        let shown = client
            .users()
            .show("org-editor")
            .include_num_followers()
            .include_datasets()
            .include_password_hash()
            .include_plugin_extras()
            .send()
            .await
            .unwrap();
        assert!(shown.num_followers.unwrap() >= 1 && shown.datasets.is_some());
        let hash = shown.password_hash.unwrap();
        assert!(hash.expose().starts_with("$pbkdf2") && !format!("{hash:?}").contains("pbkdf2"));
        // Anyone else gets no hash, and no error either.
        let seen = site.client("outsider").users().show("org-editor").include_password_hash().send().await.unwrap();
        assert_eq!((seen.password_hash, seen.email), (None, None));
        let missing = client.users().show(unused_name("missing")).send().await.unwrap_err();
        assert_eq!(missing.kind(), Some(&ActionErrorKind::NotFound));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_token_shows_whose_it_is() {
    for site in sites() {
        let editor = site.client("org-editor").users().show_self().include_num_followers().send().await.unwrap();
        assert_eq!((editor.name.as_str(), editor.email.as_deref()), ("org-editor", Some("org-editor@example.org")));
        let client = admin(&site).await;
        let show = client.users().show_self().include_datasets().include_password_hash().include_plugin_extras();
        let own = show.send().await.unwrap();
        assert!(own.datasets.is_some() && own.password_hash.is_some());
        let nobody = site.anonymous().users().show_self().send().await.unwrap_err();
        assert_eq!(nobody.kind(), Some(&ActionErrorKind::NotFound));
        let unknown = site.anonymous().with_token("eyJhbGciOiJIUzI1NiJ9.e30.x".parse().unwrap());
        assert_eq!(unknown.users().show_self().send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn users_are_suggested_for_a_part_of_their_name() {
    for site in sites() {
        let editor = site.client("org-editor");
        let suggest = || editor.users().autocomplete("org-");
        let names = |users: Vec<UserSuggestion>| users.into_iter().map(|user| user.name.to_string()).collect::<Vec<_>>();
        assert!(names(suggest().send().await.unwrap()).contains(&"org-editor".to_owned()));
        assert!(!names(suggest().ignore_self().send().await.unwrap()).contains(&"org-editor".to_owned()));
        assert_eq!(suggest().limit(1).send().await.unwrap().len(), 1);
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_user_is_created_with_every_field() {
    for site in sites() {
        let client = admin(&site).await;
        let name = unused_name("whole");
        let (whole, id) = (whole(&name), unused_id());
        let created = client.users().create(&whole, PASSWORD).id(&*id).send().await.unwrap();
        assert_eq!(created.id.as_str(), id);
        assert_eq!(
            (created.fullname.as_deref(), created.about.as_deref()),
            (Some("Nina Newcomer"), Some("Invented."))
        );
        assert_eq!((created.sysadmin, created.activity_streams_email_notifications), (true, true));
        assert_eq!(created.plugin_extras.unwrap().expose().to_string(), r#"{"tests":{"kept":true}}"#);
        let shown = client.users().show(&created.id).include_plugin_extras().send().await.unwrap();
        assert_eq!((shown.created, shown.plugin_extras.is_some()), (created.created, true));

        // From now on, the name and the address are taken.
        let again = client.users().create(&whole, PASSWORD).send().await.unwrap_err();
        assert!(again.kind().unwrap().is_validation());
        let refused = site
            .client("org-editor")
            .users()
            .create(&draft(&unused_name("refused")), PASSWORD)
            .send()
            .await
            .unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        client.users().delete(&created.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_update_sets_every_field_and_a_patch_the_address_the_picture_and_the_password() {
    for site in sites() {
        let client = admin(&site).await;
        let users = client.users();
        let hash = async |id: &str| users.show(id).include_password_hash().send().await.unwrap().password_hash.unwrap();
        let of_editor = hash("org-editor").await;
        let (user, _) = newcomer(&client, "whole-update").await;
        let whole = whole(user.name.as_str());
        users.update(&user.id, &whole).password(of_editor.clone()).send().await.unwrap();
        let updated = users.show(&user.id).include_plugin_extras().include_password_hash().send().await.unwrap();
        assert_eq!(
            (updated.fullname.as_deref(), updated.about.as_deref()),
            (Some("Nina Newcomer"), Some("Invented."))
        );
        assert_eq!(updated.image_url.as_deref(), Some("https://example.org/nina.png"));
        assert_eq!((updated.sysadmin, updated.activity_streams_email_notifications), (true, true));
        assert_eq!(updated.plugin_extras.unwrap().expose().to_string(), r#"{"tests":{"kept":true}}"#);
        assert_eq!(updated.password_hash.as_ref(), Some(&of_editor));

        let of_admin = hash("org-admin").await;
        let email = format!("{}@example.org", unused_name("moved-to"));
        let changes = UserChanges::builder().email(&*email).build().unwrap();
        let patch = users.patch(&user.id, &changes).password(of_admin.clone()).image_upload(image("patched.png"));
        let patched = patch.send().await.unwrap();
        assert_eq!(patched.email.as_deref(), Some(&*email));
        assert!(patched.image_url.unwrap().ends_with("patched.png"));
        assert_eq!(hash(user.id.as_str()).await, of_admin);
        users.delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_user_moves_to_another_site_with_the_hash_of_the_password() {
    for site in sites() {
        let client = admin(&site).await;
        let hash = client
            .users()
            .show("org-editor")
            .include_password_hash()
            .send()
            .await
            .unwrap()
            .password_hash
            .unwrap();
        let moved = client.users().create(&draft(&unused_name("moved")), hash.clone()).send().await.unwrap();
        let shown = client.users().show(&moved.id).include_password_hash().send().await.unwrap();
        assert_eq!(shown.password_hash, Some(hash));
        client.users().delete(&moved.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_new_user_comes_with_a_token_that_works_from_2_11_on() {
    for site in sites() {
        let client = admin(&site).await;
        let name = unused_name("with-token");
        let created = client.users().create(&draft(&name), PASSWORD).with_apitoken().send().await;
        if site.release.name == "2.10" {
            assert!(
                matches!(created, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))),
                "{created:?}"
            );
            continue;
        }
        let created = created.unwrap();
        let own = site.anonymous().with_token(created.token.unwrap());
        assert_eq!(own.users().show_self().send().await.unwrap().name.as_str(), &*name);
        client.users().delete(&created.id).send().await.unwrap();
        let unknown = client.with_profile(SiteProfile::unknown());
        let refused = unknown.users().create(&draft(&unused_name("unknown")), PASSWORD).with_apitoken().send().await;
        assert!(matches!(refused, Err(ClientError::Unsupported(Unsupported::UnknownRelease { .. }))));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_update_keeps_what_the_draft_does_not_set_and_clears_what_it_clears() {
    for site in sites() {
        let client = admin(&site).await;
        let (user, own) = newcomer(&client, "updated").await;
        let first = UserChanges::builder().fullname("Nina Newcomer").about("Invented.").build().unwrap();
        own.users().patch(&user.id, &first).send().await.unwrap();
        let updated = own.users().update(&user.id, &draft(user.name.as_str())).send().await.unwrap();
        assert_eq!(
            (updated.fullname.as_deref(), updated.about.as_deref()),
            (Some("Nina Newcomer"), Some("Invented."))
        );
        let clear = UserChanges::builder().about(Change::Clear).build().unwrap();
        let cleared = draft(user.name.as_str()).with(clear);
        let updated = own.users().update(&user.id, &cleared).send().await.unwrap();
        assert_eq!((updated.fullname.as_deref(), updated.about.as_deref()), (Some("Nina Newcomer"), Some("")));
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_patch_changes_what_it_names_and_ignores_what_only_a_sysadmin_may_set() {
    for site in sites() {
        let client = admin(&site).await;
        let (user, own) = newcomer(&client, "patched").await;
        let changes = UserChanges::builder()
            .fullname("Nina Newcomer")
            .about("Invented.")
            .activity_streams_email_notifications(ActivityEmails::On)
            .sysadmin(SysadminRights::Granted)
            .state(State::Deleted)
            .plugin_extras(OtherFields::default().with("tests", true))
            .build()
            .unwrap();
        let patched = own.users().patch(&user.id, &changes).send().await.unwrap();
        assert_eq!((patched.sysadmin, patched.state), (false, State::Active));
        assert!(patched.activity_streams_email_notifications);
        let shown = client.users().show(&user.id).include_plugin_extras().send().await.unwrap();
        assert_eq!(shown.plugin_extras, None);

        let cleared = UserChanges::builder()
            .about(Change::Clear)
            .activity_streams_email_notifications(ActivityEmails::Off)
            .build()
            .unwrap();
        let patched = own.users().patch(&user.id, &cleared).send().await.unwrap();
        assert_eq!((patched.about.as_deref(), patched.fullname.as_deref()), (Some(""), Some("Nina Newcomer")));
        assert!(!patched.activity_streams_email_notifications);
        for (rights, is_sysadmin) in [(SysadminRights::Granted, true), (SysadminRights::Revoked, false)] {
            let changes = UserChanges::builder().sysadmin(rights).build().unwrap();
            assert_eq!(client.users().patch(&user.id, &changes).send().await.unwrap().sysadmin, is_sysadmin);
        }
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_password_is_changed_and_a_short_one_refused_without_showing_it() {
    for site in sites() {
        let client = admin(&site).await;
        let (user, own) = newcomer(&client, "password").await;
        let hash = async || {
            client
                .users()
                .show(&user.id)
                .include_password_hash()
                .send()
                .await
                .unwrap()
                .password_hash
                .unwrap()
        };
        let before = hash().await;
        let nothing = UserChanges::builder().build().unwrap();
        own.users().patch(&user.id, &nothing).password("another-password").send().await.unwrap();
        let patched = hash().await;
        own.users()
            .update(&user.id, &draft(user.name.as_str()))
            .password("a-third-password")
            .send()
            .await
            .unwrap();
        assert!(before != patched && patched != hash().await);
        let refused = own.users().patch(&user.id, &nothing).password("hunt2r").send().await.unwrap_err();
        assert!(refused.kind().unwrap().is_validation());
        assert!(!format!("{refused} {refused:?}").contains("hunt2r"));
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_sysadmin_renames_a_user_from_2_11_on() {
    for site in sites() {
        let client = admin(&site).await;
        let (user, own) = newcomer(&client, "renamed").await;
        let name = unused_name("renamed-to");
        let changes = UserChanges::builder().name(&*name).build().unwrap();
        // A client that doesn't know the release sends the call, and each site says what it thinks of it.
        let unknown = client.with_profile(SiteProfile::unknown());
        let renamed = unknown.users().patch(&user.id, &changes).send().await;
        if site.release.name == "2.10" {
            assert!(renamed.unwrap_err().kind().unwrap().is_validation());
            let refused = client.users().patch(&user.id, &changes).send().await;
            assert!(
                matches!(refused, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))),
                "{refused:?}"
            );
        } else {
            assert_eq!(renamed.unwrap().name.as_str(), &*name);
        }
        let own_wish = UserChanges::builder().name(unused_name("own-wish")).build().unwrap();
        assert!(
            own.with_profile(SiteProfile::unknown())
                .users()
                .patch(&user.id, &own_wish)
                .send()
                .await
                .is_err()
        );
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_picture_is_uploaded_replaced_and_removed() {
    for site in sites() {
        let client = admin(&site).await;
        let name = unused_name("picture");
        let created = client
            .users()
            .create(&draft(&name), PASSWORD)
            .image_upload(image("first.png"))
            .send()
            .await
            .unwrap();
        assert!(created.image_url.unwrap().ends_with("first.png"));
        assert_eq!(shown(&created.image_display_url.unwrap()).await, (200, pixel()));
        let updated = client
            .users()
            .update(&created.id, &draft(&name))
            .image_upload(image("second.png"))
            .send()
            .await
            .unwrap();
        assert!(updated.image_url.unwrap().ends_with("second.png"));
        let nothing = UserChanges::builder().build().unwrap();
        let patched = client
            .users()
            .patch(&created.id, &nothing)
            .send_streaming(image_stream("third.png"))
            .await
            .unwrap();
        assert!(patched.image_url.unwrap().ends_with("third.png"));
        assert_eq!(shown(&patched.image_display_url.unwrap()).await, (200, pixel()));
        let removed = UserChanges::builder().image_url(Change::Clear).build().unwrap();
        assert_eq!(client.users().patch(&created.id, &removed).send().await.unwrap().image_url.as_deref(), Some(""));
        client.users().delete(&created.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_admin_of_an_organization_invites_a_user() {
    for site in sites() {
        let client = admin(&site).await;
        let email = format!("{}@example.org", unused_name("invited"));
        let invited = site.client("org-admin");
        let invited = invited.users().invite(&*email, ORGANIZATION).role(Capacity::Member).send().await.unwrap();
        assert_eq!((invited.state, invited.name.as_str().starts_with("live-invited")), (State::Pending, true));
        let members = client.organizations().show(ORGANIZATION).include_users().send().await.unwrap().users.unwrap();
        let member = members.iter().find(|user| user.id == invited.id).unwrap();
        assert_eq!(member.capacity, Some(Capacity::Member));
        let refused = site
            .client("org-editor")
            .users()
            .invite("nobody@example.org", ORGANIZATION)
            .role(Capacity::Member)
            .send()
            .await;
        assert_eq!(refused.unwrap_err().kind(), Some(&ActionErrorKind::Authorization));
        client.users().delete(&invited.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_deleted_user_loses_the_token_and_the_roles_and_can_come_back() {
    for site in sites() {
        let client = admin(&site).await;
        let (user, own) = newcomer(&client, "deleted").await;
        client
            .organizations()
            .member_create("seeded-parent-organization", &user.id)
            .role(Capacity::Member)
            .send()
            .await
            .unwrap();
        client.users().delete(&user.id).send().await.unwrap();
        assert_eq!(client.users().show(&user.id).send().await.unwrap().state, State::Deleted);
        assert!(own.users().show_self().send().await.is_err());
        assert_eq!(client.users().list().q(user.name.as_str()).send().await.unwrap(), []);

        let back = UserChanges::builder().state(State::Active).build().unwrap();
        assert_eq!(client.users().patch(&user.id, &back).send().await.unwrap().state, State::Active);
        let members = client
            .organizations()
            .show("seeded-parent-organization")
            .include_users()
            .send()
            .await
            .unwrap()
            .users
            .unwrap();
        assert!(members.iter().all(|member| member.id != user.id));
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_token_is_created_and_works() {
    for site in sites() {
        let client = admin(&site).await;
        let (user, own) = newcomer(&client, "token").await;
        let created = own.api_tokens().create(&user.name, "import").send().await.unwrap();
        assert_eq!(created.id.is_some(), site.release.name == "2.12");
        assert!(!format!("{created:?}").contains(created.token.expose()));
        assert_eq!(client.with_token(created.token).users().show_self().send().await.unwrap().id, user.id);
        // CKAN ignores an argument that none of the site's plugins knows.
        let other = OtherFields::default().with("unused", "a");
        let created = own.api_tokens().create(&user.name, "with-more").other(other).send().await.unwrap();
        assert_eq!(client.with_token(created.token).users().show_self().send().await.unwrap().id, user.id);
        let refused = own.api_tokens().create("org-editor", "import").send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_tokens_of_a_user_are_listed_without_the_tokens() {
    for site in sites() {
        let client = admin(&site).await;
        let (user, own) = newcomer(&client, "tokens").await;
        own.api_tokens().create(&user.name, "import").send().await.unwrap();
        let listed = own.api_tokens().list(&user.name).send().await.unwrap();
        let mut names: Vec<_> = listed.iter().filter_map(|token| token.name.as_deref()).collect();
        names.sort_unstable();
        assert_eq!((names, &listed[0].user_id), (vec!["import", "live"], &user.id));
        // The token we made this call with counts as used.
        assert!(listed.iter().any(|token| token.last_access.is_some()));
        let refused = site.client("org-editor").api_tokens().list(&user.name).send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_token_is_revoked_by_its_id_or_by_itself() {
    for site in sites() {
        let client = admin(&site).await;
        let (user, own) = newcomer(&client, "revoked").await;
        let (first, second) = (
            own.api_tokens().create(&user.name, "first").send().await.unwrap().token,
            own.api_tokens().create(&user.name, "second").send().await.unwrap().token,
        );
        let works = async |token: &SecretToken| client.with_token(token.clone()).users().show_self().send().await.is_ok();
        let listed = own.api_tokens().list(&user.name).send().await.unwrap();
        let id = &listed.iter().find(|token| token.name.as_deref() == Some("first")).unwrap().id;
        assert!(works(&first).await && works(&second).await);
        own.api_tokens().revoke(id).send().await.unwrap();
        assert!(!works(&first).await && works(&second).await);
        own.api_tokens().revoke(second.clone()).send().await.unwrap();
        assert!(!works(&second).await);

        // CKAN doesn't tell a sysadmin that there's no such token.
        client.api_tokens().revoke(RecordId::from("missing")).send().await.unwrap();
        let refused = own.api_tokens().revoke(RecordId::from("missing")).send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        client.users().delete(&user.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_lifetime_is_not_sent_to_a_site_that_would_ignore_it() {
    for site in sites() {
        let day = Duration::from_hours(24);
        let (known, unknown) = (admin(&site).await, site.client("org-editor"));
        let refused = known.api_tokens().create("org-editor", "expiring").expires_in(day).send().await;
        assert!(
            matches!(refused, Err(ClientError::Unsupported(Unsupported::MissingPlugin { .. }))),
            "{refused:?}"
        );
        let refused = unknown.api_tokens().create("org-editor", "expiring").expires_in(day).send().await;
        assert!(
            matches!(refused, Err(ClientError::Unsupported(Unsupported::UnknownPlugins { .. }))),
            "{refused:?}"
        );
    }
}
