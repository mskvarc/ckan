//! The site's status, its release and plugins, the token, and the errors.

use crate::{
    datasets::draft,
    site::{AnyAction, SITE_ADMIN, admin, sites, transport, unused_name},
};
use ckan::{
    client::{Client, ClientError},
    http::{ActionErrorKind, Coverage, ResponseError, SiteProfile},
    model::{CkanVersion, PluginName, ResourceDraft},
};
use http::{
    HeaderName,
    HeaderValue,
    StatusCode,
    header::{AUTHORIZATION, CONTENT_TYPE},
};
use serde_json::json;

#[tokio::test]
#[ignore = "needs the test sites"]
async fn status_show_tells_a_sysadmin_the_version_and_the_plugins() {
    for site in sites() {
        let status = site.client(SITE_ADMIN).site().status_show().send().await.unwrap();
        assert_eq!(status.ckan_version.unwrap().as_str(), site.release.version);
        assert_eq!(
            status.extensions.unwrap().iter().map(PluginName::as_str).collect::<Vec<_>>(),
            site.release.plugins
        );
        assert_eq!(status.site_url.as_str(), format!("{}/", site.address()));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn status_show_tells_nobody_else_the_version() {
    for site in sites() {
        for client in [site.anonymous(), site.client("org-admin")] {
            let status = client.site().status_show().send().await.unwrap();
            assert_eq!(status.ckan_version, None);
            assert_eq!(status.extensions.unwrap().len(), site.release.plugins.len());
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn detect_finds_the_release_and_the_plugins() {
    for site in sites() {
        let client = site.client(SITE_ADMIN).detect().await.unwrap();
        let profile = client.endpoint().profile();
        assert_eq!(profile.version(), Some(site.release.version.parse().unwrap()));
        assert_eq!(profile.coverage(), Coverage::Tested);
        assert_eq!((profile.has_plugin("datastore"), profile.has_plugin("harvest")), (Some(true), Some(false)));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn detect_on_a_site_that_hides_its_version_finds_the_plugins_alone() {
    for site in sites() {
        let detected = site.anonymous().detect().await.unwrap();
        assert_eq!(detected.endpoint().profile().version(), None);
        assert_eq!(detected.endpoint().profile().coverage(), Coverage::Unknown);
        assert_eq!(detected.endpoint().profile().has_plugin("datastore"), Some(true));

        let known = SiteProfile::builder().version(CkanVersion::new(2, 11, 0)).build();
        let detected = site.anonymous().with_profile(known).detect().await.unwrap();
        assert_eq!(detected.endpoint().profile().version(), Some(CkanVersion::new(2, 11, 0)));
        assert_eq!(detected.endpoint().profile().has_plugin("datastore"), Some(true));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_token_with_a_prefix_is_ignored_without_an_error() {
    for site in sites() {
        let prefixed = HeaderValue::try_from(format!("Bearer {}", site.token(SITE_ADMIN))).unwrap();
        // The client refuses a token like this, so we send it as a header that the client treats like any other.
        let client = Client::builder()
            .base_url(site.address().parse().unwrap())
            .token_header(HeaderName::from_static("x-unused"))
            .transport(transport())
            .build()
            .unwrap()
            .with_header(AUTHORIZATION, prefixed)
            .unwrap();
        assert_eq!(client.site().status_show().send().await.unwrap().ckan_version, None);
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_token_in_the_header_a_site_is_set_up_with_is_read() {
    for site in sites() {
        let client = Client::builder()
            .base_url(site.address().parse().unwrap())
            .token(site.token(SITE_ADMIN).parse().unwrap())
            .token_header(HeaderName::from_static("x-ckan-api-key"))
            .transport(transport())
            .build()
            .unwrap();
        let status = client.site().status_show().send().await.unwrap();
        // CKAN 2.10 also reads `X-CKAN-API-Key` by default, while later releases only read `Authorization`.
        assert_eq!(status.ckan_version.is_some(), site.release.name == "2.10", "{}", site.release.name);
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_answer_comes_with_its_head_and_what_ckan_writes_beside_the_result() {
    for site in sites() {
        let client = admin(&site).await;
        let with_heads = client.with_heads();
        let name = unused_name("answered");
        let created = with_heads.datasets().create(&draft(&name, "First")).send().await.unwrap();
        assert_eq!((created.head.status, created.result.name.as_str()), (StatusCode::OK, &*name));
        assert!(created.head.headers[CONTENT_TYPE].to_str().unwrap().starts_with("application/json"));
        let help = created.help.unwrap();
        assert_eq!((help.path(), help.query()), ("/api/3/action/help_show", Some("name=package_create")));

        // Of the actions that change a dataset, only an update names it in the answer, and only from 2.12 on.
        let none: [ResourceDraft; 0] = [];
        let updated = with_heads
            .datasets()
            .update(&*name, &draft(&name, "Second"))
            .resources(none)
            .send()
            .await
            .unwrap();
        let changed = updated.changed_entities.map(|changed| changed.of("packages").to_vec());
        let expected = (site.release.name == "2.12").then(|| vec![created.result.id]);
        assert_eq!((created.changed_entities, changed), (None, expected));

        let mut pages = with_heads.datasets().search().rows(1).pages();
        assert_eq!(pages.next().await.unwrap().unwrap().head.status, StatusCode::OK);
        client.datasets().purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_error_of_a_site_has_its_kind() {
    for site in sites() {
        let client = site.anonymous();
        let missing = client
            .send(&AnyAction::new("package_show", json!({ "id": "no-such-dataset" })))
            .await
            .unwrap_err();
        assert_eq!(missing.kind(), Some(&ActionErrorKind::NotFound));

        let private = client
            .send(&AnyAction::new("package_show", json!({ "id": "seeded-private-dataset" })))
            .await
            .unwrap_err();
        assert_eq!(private.kind(), Some(&ActionErrorKind::Authorization));

        let nameless = client.send(&AnyAction::new("package_show", json!({}))).await.unwrap_err();
        let Some(ActionErrorKind::Validation(errors)) = nameless.kind() else {
            panic!("{nameless:?}");
        };
        assert_eq!(errors.of(["name_or_id"]), ["Missing value"]);

        let unknown = client.send(&AnyAction::new("no_such_action", json!({}))).await.unwrap_err();
        assert!(matches!(unknown, ClientError::Response(ResponseError::BadRequest { .. })));
    }
}
