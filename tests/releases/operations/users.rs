//! Operations on users and their API tokens.

use crate::{
    operations::profile_with,
    recorded::Exchange,
    release::supported,
    replay::{Replay, assert_whole, assert_whole_but_for_nulls, exchanges, image, read, replayed, response, sent},
};
use bytes::Bytes;
use ckan::{
    http::{
        ActionErrorKind,
        ApiEndpoint,
        RequestError,
        SiteProfile,
        Unsupported,
        decode,
        operation::{
            ApiTokenCreate,
            ApiTokenList,
            ApiTokenRevoke,
            Operation,
            UserAutocomplete,
            UserCreate,
            UserDelete,
            UserInvite,
            UserList,
            UserListNames,
            UserPatch,
            UserShow,
            UserShowSelf,
            UserUpdate,
        },
    },
    model::{
        ActivityEmails,
        Capacity,
        CkanVersion,
        OtherFields,
        PasswordHash,
        RecordId,
        SecretToken,
        State,
        SysadminRights,
        User,
        UserChanges,
        UserDraft,
        UserOrder,
    },
};
use http::Response;
use serde_json::{Value, json};
use std::time::Duration;

/// The password of every user the recorder creates.
const PASSWORD: &str = "throwaway-password";

/// A draft with the name and the address from a recorded call.
fn known(exchange: &Exchange, part: &str) -> UserDraft {
    let field = |name| sent(exchange, &format!("/{part}/{name}"));
    UserDraft::builder().name(field("name")).email(field("email")).build().unwrap()
}

#[test]
fn user_list_returns_users_or_their_names() {
    for exchange in exchanges("user_list") {
        let users = replayed(&UserList::builder().q("org-").order_by(UserOrder::Name).build(), &exchange);
        assert_whole_but_for_nulls(&users, exchange.response.success());
        assert_eq!(
            users.iter().map(|user| user.name.as_str()).collect::<Vec<_>>(),
            ["org-admin", "org-editor", "org-member"]
        );
    }
    for exchange in exchanges("user_list.names") {
        let names = replayed(&UserListNames::builder().include_site_user().build(), &exchange);
        assert_whole(&names, exchange.response.success());
        assert!(names.iter().any(|name| name.as_str() == "org-admin"));
    }
}

#[test]
fn user_list_finds_an_address_in_any_case_only_from_2_12_on() {
    for exchange in exchanges("user_list.email") {
        assert_eq!(replayed(&UserList::builder().email("org-editor@example.org").build(), &exchange).len(), 1);
    }
    for exchange in exchanges("user_list.email-in-capitals") {
        let users = replayed(&UserList::builder().email("ORG-EDITOR@example.org").build(), &exchange);
        assert_eq!(users.len(), usize::from(exchange.release == "2.12"));
    }
}

#[test]
fn names_cannot_be_sorted_by_the_number_of_datasets() {
    for exchange in exchanges("user_list.names-by-dataset-count") {
        let list = UserListNames::builder().order_by(UserOrder::NumberCreatedPackages).build();
        assert_eq!(read(&list, &exchange).unwrap_err().action_error().unwrap().kind, ActionErrorKind::Internal);
    }
}

#[test]
fn user_show_returns_what_the_caller_may_see() {
    for exchange in exchanges("user_show") {
        let user = replayed(&UserShow::builder("org-editor").build(), &exchange);
        assert_whole_but_for_nulls(&user, exchange.response.success());
        assert_eq!((user.email.as_deref(), user.state), (Some("org-editor@example.org"), State::Active));
        assert!(user.other.is_empty());
    }
    for exchange in exchanges("user_show.another-user") {
        let user = replayed(&UserShow::builder("org-editor").build(), &exchange);
        assert_eq!((user.email, user.apikey, user.password_hash), (None, None, None));
    }
    for exchange in exchanges("user_show.options") {
        let show = UserShow::builder("org-editor")
            .include_datasets()
            .include_num_followers()
            .include_password_hash()
            .include_plugin_extras()
            .build();
        let user = replayed(&show, &exchange);
        assert_whole_but_for_nulls(&user, exchange.response.success());
        assert_eq!((user.num_followers, user.password_hash), (Some(1), Some("[redacted]".into())));
        assert_ne!(user.datasets.unwrap().len(), 0);
    }
}

#[test]
fn user_show_without_a_user_shows_the_caller() {
    for exchange in exchanges("user_show.self") {
        assert_eq!(replayed(&UserShowSelf::builder().build(), &exchange).name.as_str(), "org-editor");
    }
    for exchange in exchanges("user_show.nobody") {
        let error = read(&UserShowSelf::builder().build(), &exchange).unwrap_err();
        assert_eq!(error.action_error().unwrap().kind, ActionErrorKind::NotFound);
    }
}

#[test]
fn user_autocomplete_suggests_users() {
    for exchange in exchanges("user_autocomplete") {
        let suggested = replayed(&UserAutocomplete::builder("org").limit(3).build(), &exchange);
        assert_whole(&suggested, exchange.response.success());
        assert_eq!(suggested.len(), 3);
    }
    for exchange in exchanges("user_autocomplete.without-self") {
        let suggested = replayed(&UserAutocomplete::builder("org-").ignore_self().build(), &exchange);
        assert_eq!(suggested.iter().map(|user| user.name.as_str()).filter(|name| *name == "org-editor").count(), 0);
        assert_eq!(suggested.len(), 2);
    }
    for exchange in exchanges("user_autocomplete.email") {
        // From 2.11 on, a sysadmin can find a user by the address.
        let suggested = replayed(&UserAutocomplete::builder("outsider@example.org").build(), &exchange);
        assert_eq!(suggested.len(), usize::from(exchange.release != "2.10"));
    }
}

#[test]
fn user_create_sends_the_draft_and_the_password() {
    for exchange in exchanges("user_create") {
        let draft = UserDraft::builder()
            .name("recorded-user")
            .email("recorded-user@example.org")
            .fullname("Rita Recorded")
            .about("Invented.")
            .image_url("https://example.org/rita.png")
            .plugin_extras(OtherFields::default().with("recorder", OtherFields::default().with("note", "kept")))
            .build()
            .unwrap();
        let user = replayed(&UserCreate::builder(&draft, PASSWORD).build(), &exchange);
        assert_whole_but_for_nulls(&user, exchange.response.success());
        assert_eq!(user.plugin_extras.unwrap().expose().to_string(), r#"{"recorder":{"note":"kept"}}"#);
        assert_eq!((user.token, user.last_active), (None, None));
    }
    for exchange in exchanges("user_create.id") {
        let id = sent(&exchange, "/body/id");
        let created = replayed(&UserCreate::builder(&known(&exchange, "body"), PASSWORD).id(id).build(), &exchange);
        assert_eq!(created.id.as_str(), id);
    }
    for exchange in exchanges("user_create.upload") {
        let draft = known(&exchange, "form");
        let create = UserCreate::builder(&draft, PASSWORD).image_upload(image()).build();
        assert!(replayed(&create, &exchange).image_url.unwrap().ends_with("logo.png"));
    }
}

#[test]
fn a_new_user_comes_with_a_token_from_2_11_on() {
    for exchange in exchanges("user_create.with-token") {
        let draft = known(&exchange, "body");
        let create = UserCreate::builder(&draft, PASSWORD).with_apitoken().build();
        if exchange.release == "2.10" {
            // The client doesn't send this to 2.10, which creates the user without a token.
            assert_eq!(read(&create, &exchange).unwrap().result.token, None);
            continue;
        }
        assert_eq!(replayed(&create, &exchange).token, Some("[redacted]".parse().unwrap()));
    }
}

#[test]
fn a_hash_takes_the_place_of_a_password() {
    let draft = UserDraft::builder()
        .name("ada")
        .email("ada@example.org")
        .activity_streams_email_notifications(ActivityEmails::On)
        .sysadmin(SysadminRights::Revoked)
        .state(State::Active)
        .build()
        .unwrap();
    let create = UserCreate::builder(&draft, PasswordHash::from("$2$x")).build();
    assert_eq!(
        serde_json::to_value(create).unwrap(),
        json!({
            "name": "ada", "email": "ada@example.org", "activity_streams_email_notifications": true, "sysadmin": false, "state": "active",
            "password_hash": "$2$x"
        })
    );
}

#[test]
fn user_update_and_user_patch_change_a_user() {
    for exchange in exchanges("user_update") {
        let draft = UserDraft::builder()
            .name(sent(&exchange, "/body/name"))
            .email(sent(&exchange, "/body/email"))
            .fullname("Rita Updated")
            .build()
            .unwrap();
        let user = replayed(&UserUpdate::builder(sent(&exchange, "/body/id"), &draft).build(), &exchange);
        assert_whole_but_for_nulls(&user, exchange.response.success());
        // An update keeps whatever you don't mention.
        assert_eq!((user.fullname.as_deref(), user.about.as_deref()), (Some("Rita Updated"), Some("Invented.")));
    }
    for exchange in exchanges("user_patch") {
        let changes = UserChanges::builder().about("Patched.").build().unwrap();
        let user = replayed(&UserPatch::builder(sent(&exchange, "/body/id"), &changes).build(), &exchange);
        assert_whole_but_for_nulls(&user, exchange.response.success());
        assert_eq!((user.fullname.as_deref(), user.about.as_deref()), (Some("Rita Updated"), Some("Patched.")));
    }
    let nothing = UserChanges::builder().build().unwrap();
    for exchange in exchanges("user_patch.password") {
        let patch = UserPatch::builder(sent(&exchange, "/body/id"), &nothing)
            .password(format!("{PASSWORD}-changed"))
            .build();
        replayed(&patch, &exchange);
    }
    for exchange in exchanges("user_update.upload") {
        let draft = known(&exchange, "form");
        let update = UserUpdate::builder(sent(&exchange, "/form/id"), &draft).image_upload(image()).build();
        assert!(replayed(&update, &exchange).image_url.unwrap().ends_with("logo.png"));
    }
    for exchange in exchanges("user_patch.upload") {
        let patch = UserPatch::builder(sent(&exchange, "/form/id"), &nothing).image_upload(image()).build();
        assert!(replayed(&patch, &exchange).image_url.unwrap().ends_with("logo.png"));
    }
}

#[test]
fn a_user_is_renamed_from_2_11_on() {
    let changes = UserChanges::builder().name("recorded-user-renamed").build().unwrap();
    for exchange in exchanges("user_patch.name") {
        let patch = UserPatch::builder(sent(&exchange, "/body/id"), &changes).build();
        if exchange.release == "2.10" {
            assert!(read(&patch, &exchange).unwrap_err().action_error().unwrap().kind.is_validation());
            let profile = SiteProfile::builder().version(CkanVersion::new(2, 10, 11)).build();
            assert!(matches!(profile.check(&patch.requirement()), Err(Unsupported::OlderRelease { .. })));
            continue;
        }
        assert_eq!(replayed(&patch, &exchange).name.as_str(), "recorded-user-renamed");
    }
    // 2.10 clearly says that it refuses the name, so the client does send it to a site of unknown release.
    let patch = UserPatch::builder("ada", &changes).build();
    assert!(SiteProfile::unknown().check(&patch.requirement()).is_ok());
}

#[test]
fn user_invite_returns_a_user_who_is_pending() {
    for exchange in exchanges("user_invite") {
        let invite = UserInvite::builder(sent(&exchange, "/body/email"), "seeded-organization")
            .role(Capacity::Member)
            .build();
        let user = replayed(&invite, &exchange);
        assert_whole_but_for_nulls(&user, exchange.response.success());
        assert_eq!(user.state, State::Pending);
    }
}

#[test]
fn user_delete_names_the_user() {
    for exchange in exchanges("user_delete") {
        replayed(&UserDelete::builder(sent(&exchange, "/body/id")).build(), &exchange);
    }
}

#[test]
fn a_user_of_an_old_database_is_read_with_the_fields_empty() {
    let assert_is_empty = |user: &User| {
        assert_eq!((&user.fullname, &user.about, &user.image_url), (&None, &None, &None));
        assert_eq!((user.created, user.last_active, &user.email), (None, None, &None));
        assert_eq!((user.sysadmin, user.activity_streams_email_notifications), (false, false));
    };
    for exchange in exchanges("user_show.old-database") {
        assert_is_empty(&replayed(&UserShow::builder("recorded-old-user").build(), &exchange));
    }
    for exchange in exchanges("user_list.old-database") {
        assert_is_empty(&replayed(&UserList::builder().q("recorded-old-user").build(), &exchange)[0]);
    }
    for exchange in exchanges("user_autocomplete.old-database") {
        assert_eq!(replayed(&UserAutocomplete::builder("recorded-old-user").build(), &exchange)[0].fullname, None);
    }
    for exchange in exchanges("user_patch.old-database") {
        // No patch goes through without an address.
        let changes = UserChanges::builder().about("Patched.").build().unwrap();
        let error = read(&UserPatch::builder("recorded-old-user", &changes).build(), &exchange).unwrap_err();
        assert!(error.action_error().unwrap().kind.is_validation());
    }
    for exchange in exchanges("api_token_list.old-database") {
        let tokens = replayed(&ApiTokenList::builder("recorded-old-user").build(), &exchange);
        assert_eq!((&tokens[0].name, tokens[0].created_at), (&None, None));
    }
}

#[test]
fn api_token_create_returns_the_token_and_from_2_12_on_its_id() {
    for exchange in exchanges("api_token_create") {
        let created = replayed(&ApiTokenCreate::builder("org-editor", "recorded").build(), &exchange);
        assert_whole(&created, exchange.response.success());
        assert_eq!(created.token.expose(), "[redacted]");
        assert_eq!(created.id.is_some(), exchange.release == "2.12");
    }
}

#[test]
fn a_lifetime_is_sent_only_to_a_site_that_is_known_to_have_the_plugin() {
    let expiring = ApiTokenCreate::builder("org-editor", "recorded").expires_in(Duration::from_secs(3600)).build();
    for (release, exchange) in supported().iter().zip(exchanges("api_token_create.expiring")) {
        let with_plugin = profile_with(release, Some("expire_api_token"));
        let request = |profile| {
            let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).profile(profile);
            endpoint.build().unwrap().request(&expiring)
        };
        let body: Value = serde_json::from_slice(request(with_plugin).unwrap().body()).unwrap();
        assert_eq!(body, exchange.request["body"]);
        read(&expiring, &exchange).unwrap();
        // Any other site would answer with a token that never expires.
        for profile in [profile_with(release, None), SiteProfile::unknown()] {
            assert!(matches!(request(profile), Err(RequestError::Unsupported(_))));
        }
    }
    for exchange in exchanges("api_token_create.without-lifetime") {
        let error = read(&ApiTokenCreate::builder("org-editor", "recorded").build(), &exchange).unwrap_err();
        assert!(error.action_error().unwrap().kind.is_validation());
    }
}

#[test]
fn the_arguments_of_a_plugin_are_sent_beside_those_of_ckan() {
    let create = ApiTokenCreate::builder("ada", "import")
        .other(OtherFields::default().with("scope", "read"))
        .build();
    assert_eq!(
        serde_json::to_value(create).unwrap(),
        json!({ "user": "ada", "name": "import", "scope": "read" })
    );
}

#[test]
fn api_token_list_and_api_token_revoke_know_a_token_by_its_id() {
    for exchange in exchanges("api_token_list") {
        let tokens = replayed(&ApiTokenList::builder("org-editor").build(), &exchange);
        assert_whole(&tokens, exchange.response.success());
        assert!(tokens.iter().any(|token| token.name.as_deref() == Some("recorded")));
    }
    for exchange in exchanges("api_token_revoke") {
        replayed(&ApiTokenRevoke::builder(RecordId::from(sent(&exchange, "/body/jti"))).build(), &exchange);
    }
    for exchange in exchanges("api_token_revoke.token") {
        let token: SecretToken = "[redacted]".parse().unwrap();
        replayed(&ApiTokenRevoke::builder(token).build(), &exchange);
    }
}

/// The secret in each of the answers below.
const SECRET: &str = "hunter2-hunter2";

#[test]
fn no_operation_and_no_answer_shows_a_secret() {
    let draft = UserDraft::builder()
        .name("ada")
        .email("ada@example.org")
        .plugin_extras(OtherFields::default().with("two_factor", SECRET))
        .build()
        .unwrap();
    let changes = UserChanges::builder()
        .plugin_extras(OtherFields::default().with("two_factor", SECRET))
        .build()
        .unwrap();
    let token: SecretToken = SECRET.parse().unwrap();
    let shown = [
        format!("{:?}", UserCreate::builder(&draft, SECRET).build()),
        format!("{:?}", UserCreate::builder(&draft, PasswordHash::from(SECRET)).build()),
        format!("{:?}", UserUpdate::builder("ada", &draft).password(SECRET).build()),
        format!("{:?}", UserPatch::builder("ada", &changes).password(SECRET).build()),
        format!("{:?}", ApiTokenRevoke::builder(token).build()),
        format!("{:?}", UserCreate::builder(&draft, SECRET).build().arguments(&SiteProfile::unknown()).unwrap()),
    ];
    assert!(shown.iter().all(|text| !text.contains("hunter2")), "{shown:?}");

    let exchange = exchanges("user_show.options").pop().unwrap();
    let mut answer = exchange.response.success().clone();
    for (name, value) in [
        ("apikey", json!(SECRET)),
        ("password_hash", json!(SECRET)),
        ("token", json!(SECRET)),
        ("plugin_extras", json!({ "two_factor": SECRET })),
    ] {
        answer[name] = value;
    }
    let user = decode(&UserShow::builder("a").build(), answering(&answer)).unwrap();
    assert_eq!(user.result.apikey.as_ref().unwrap().expose(), SECRET);
    assert!(!format!("{user:?}").contains("hunter2"));
    let created = decode(&ApiTokenCreate::builder("a", "b").build(), answering(&json!({ "token": SECRET }))).unwrap();
    assert!(!format!("{created:?}").contains("hunter2"));
}

/// A successful answer with `result`.
fn answering(result: &Value) -> Response<Bytes> {
    Response::new(json!({ "success": true, "result": result }).to_string().into())
}

#[test]
fn no_error_about_an_answer_of_another_shape_shows_a_secret() {
    /// Every text an error and its causes have, and their debug form.
    fn told<O: Operation>(operation: &O, result: &Value) -> String {
        let error = decode(operation, answering(result)).map(|_| ()).unwrap_err();
        let error = anyhow::Error::from(error);
        format!("{error} {error:#} {error:?}")
    }
    let create = ApiTokenCreate::builder("a", "b").build();
    for result in [
        json!(SECRET),
        json!([SECRET]),
        json!({ "token": [SECRET] }),
        json!({ "token": format!("Bearer {SECRET}") }),
    ] {
        let told = told(&create, &result);
        assert!(!told.contains("hunter2"), "{told}");
    }
    let whole = exchanges("user_show").pop().unwrap().response.success().clone();
    for (name, value) in [("apikey", json!([SECRET])), ("plugin_extras", json!(SECRET)), ("token", json!({ "a": SECRET }))] {
        let mut result = whole.clone();
        result[name] = value;
        let told = told(&UserShowSelf::builder().build(), &result);
        assert!(!told.contains("hunter2"), "{told}");
    }
}

#[tokio::test]
async fn an_error_of_the_client_about_a_password_does_not_show_it() {
    let draft = UserDraft::builder().name("ada").email("ada@example.org").build().unwrap();
    for exchange in exchanges("user_create.id-no-uuid") {
        if exchange.release == "2.10" {
            continue;
        }
        assert_eq!(response(&exchange).status(), 409);
        let (client, replay) = Replay::client(&exchange);
        let error = client.users().create(&draft, SECRET).send().await.unwrap_err();
        assert!(!format!("{error} {error:?}").contains("hunter2"));
        assert!(String::from_utf8_lossy(replay.requests()[0].body()).contains(SECRET));
    }
}
