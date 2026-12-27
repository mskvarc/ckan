//! The settings, the licenses and the documentation, on every test site.

use crate::{
    people::{image, image_stream, pixel, shown},
    site::{admin, sites},
};
use ckan::{
    client::{Client, ClientError, ReqwestTransport},
    http::{ActionErrorKind, SiteProfile, Unsupported},
    model::{ConfigOption, ConfigValue, LicenseConformance},
};
use indexmap::IndexMap;

/// The value a setting has now.
async fn value(client: &Client<ReqwestTransport>, option: &str) -> Option<ConfigValue> {
    client.site().config_option_show(option).send().await.unwrap()
}

/// Lets a test change a setting, then writes the original value back, even if the test fails.
async fn changing<F: Future<Output = ()> + Send + 'static>(client: &Client<ReqwestTransport>, option: &'static str, test: F) {
    let before = value(client, option).await.expect("the setting has a value");
    let outcome = tokio::spawn(test).await;
    let back = client.site().config_option_update().options([(option, before.expose())]);
    back.send().await.expect("the old value is written back");
    assert_eq!(value(client, option).await, Some(before));
    outcome.unwrap();
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_setting_is_changed_for_everyone_and_written_back() {
    const INTRODUCTION: &str = "ckan.site_intro_text";
    const ABOUT: &str = "ckan.site_about";
    for site in sites() {
        let client = admin(&site).await;
        let options = client.site().config_option_list().send().await.unwrap();
        assert!([INTRODUCTION, ABOUT].iter().all(|name| options.contains(&ConfigOption::from(*name))));
        let changed = client.clone();
        let test = async move {
            let update = changed.site().config_option_update().options([(INTRODUCTION, "Welcome"), (ABOUT, "")]);
            let answered = update.send().await.unwrap();
            assert_eq!(answered[&ConfigOption::from(INTRODUCTION)], Some("Welcome".into()));
            assert_eq!(value(&changed, INTRODUCTION).await.unwrap().expose(), "Welcome");

            // If CKAN doesn't know one of the settings, it changes none of them.
            let update = changed
                .site()
                .config_option_update()
                .options([(INTRODUCTION, "Hello"), ("no.such.option", "x")]);
            let refused = update.send().await.unwrap_err();
            assert!(matches!(refused.kind(), Some(ActionErrorKind::Validation(_))));
            assert_eq!(value(&changed, INTRODUCTION).await.unwrap().expose(), "Welcome");
            let refused = changed.site().config_option_show("ckan.site_id").send().await.unwrap_err();
            assert!(matches!(refused.kind(), Some(ActionErrorKind::Validation(_))));

            // The setting is part of the page that everyone sees.
            assert!(String::from_utf8_lossy(&shown(&site.address()).await.1).contains("Welcome"));
            let refused = site.client("org-admin").site().config_option_list().send().await.unwrap_err();
            assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        };
        changing(&client, INTRODUCTION, test).await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_logo_is_uploaded_replaced_and_removed() {
    const LOGO: &str = "ckan.site_logo";
    for site in sites() {
        let client = admin(&site).await;
        let changed = client.clone();
        let test = async move {
            let settings = changed.site();
            let whole = settings.config_option_update().logo_upload(image("logo.png")).send().await;
            let streamed = settings.config_option_update().send_streaming(image_stream("other.png")).await;
            if site.release.name != "2.12" {
                for unsent in [whole, streamed] {
                    assert!(matches!(unsent, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
                }
                // A client that doesn't know the release sends the logo, because the site may be configured to take
                // one. This site isn't, and says so.
                let unknown = changed.with_profile(SiteProfile::unknown());
                let refused = unknown.site().config_option_update().logo_upload(image("logo.png")).send().await;
                assert!(matches!(refused.unwrap_err().kind(), Some(ActionErrorKind::Validation(_))));
                return;
            }
            let name = |answered: Result<_, _>| {
                let answered: IndexMap<ConfigOption, Option<ConfigValue>> = answered.unwrap();
                answered[&ConfigOption::from(LOGO)].as_ref().unwrap().expose().to_owned()
            };
            let (first, second) = (name(whole), name(streamed));
            assert!(first.ends_with("logo.png") && second.ends_with("other.png"));
            let address = value(&changed, LOGO).await.unwrap().expose().to_owned();
            assert!(address.ends_with(&second), "{address}");
            assert_eq!(shown(&address).await, (200, pixel()));

            settings.config_option_update().options([(LOGO, "")]).send().await.unwrap();
            assert_eq!(value(&changed, LOGO).await.unwrap().expose(), "");
        };
        changing(&client, LOGO, test).await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn anyone_can_read_the_licenses_and_the_documentation() {
    for site in sites() {
        let client = site.anonymous();
        let licenses = client.site().license_list().send().await.unwrap();
        let open = licenses.iter().find(|license| license.id.as_str() == "odc-by").unwrap();
        assert_eq!((open.domain_data, open.is_generic), (Some(true), Some(false)));
        assert_eq!(open.od_conformance, Some(LicenseConformance::Approved));

        let text = client.site().help_show("license_list").send().await.unwrap().unwrap();
        assert!(text.contains("licenses"));
        let missing = client.site().help_show("no_such_action").send().await.unwrap_err();
        assert_eq!(missing.kind(), Some(&ActionErrorKind::NotFound));
    }
}
