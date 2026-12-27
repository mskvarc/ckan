//! Operations on the site itself, and the profile that `detect` makes from `status_show`.

use crate::{
    operations::profile,
    recorded::recorded,
    release::supported,
    replay::{Replay, assert_request, exchanges, image, read, replayed},
};
use ckan::{
    client::ClientError,
    http::{
        ActionErrorKind,
        ApiEndpoint,
        Coverage,
        RequestError,
        ResponseError,
        SiteProfile,
        Unsupported,
        operation::{ConfigOptionList, ConfigOptionShow, ConfigOptionUpdate, HelpShow, LicenseList, Operation, StatusShow},
    },
    model::{CkanVersion, ConfigOption, LicenseConformance, PluginName, RawJson},
};

#[test]
fn status_show_writes_the_recorded_request() {
    for release in supported() {
        assert_request(&StatusShow::builder().build(), &recorded(&release.name)["status_show"]);
    }
}

#[test]
fn status_show_reads_the_answer_of_every_release() {
    for release in supported() {
        let status = read(&StatusShow::builder().build(), &recorded(&release.name)["status_show"]).unwrap().result;
        assert_eq!(status.site_title, "CKAN");
        assert_eq!(status.site_description, "");
        assert_eq!(status.site_url.as_str(), format!("http://localhost:{}/", release.port));
        assert_eq!(status.locale_default.as_str(), "en");
        assert_eq!(status.error_emails_to.as_deref(), Some(""));
        assert_eq!(status.extensions.unwrap().iter().map(PluginName::as_str).collect::<Vec<_>>(), release.plugins);
        assert_eq!(status.ckan_version.unwrap().as_str(), release.version);
        assert!(status.other.is_empty());
    }
}

#[test]
fn status_show_reads_a_site_that_hides_its_version() {
    for release in supported() {
        let status = read(&StatusShow::builder().build(), &recorded(&release.name)["status_show.hidden-version"])
            .unwrap()
            .result;
        assert_eq!(status.ckan_version, None);
        assert_eq!(status.extensions.unwrap().len(), release.plugins.len());
    }
}

#[tokio::test]
async fn detect_fills_the_profile_of_the_new_client_and_leaves_the_old_one() {
    for release in supported() {
        let (client, _) = Replay::client(&recorded(&release.name)["status_show"]);
        let detected = client.detect().await.unwrap();
        assert_eq!(*detected.endpoint().profile(), profile(&release));
        assert_eq!(detected.endpoint().profile().coverage(), Coverage::Tested);
        assert_eq!(*client.endpoint().profile(), SiteProfile::unknown());
    }
}

#[test]
fn only_the_supported_releases_are_the_tested_ones() {
    let versions: Vec<CkanVersion> = supported().iter().map(|release| release.version.parse().unwrap()).collect();
    let coverage = |major, minor| {
        let version = CkanVersion::new(major, minor, 0);
        SiteProfile::builder().version(version).build().coverage()
    };
    let (oldest, latest) = (versions[0], versions[versions.len() - 1]);
    assert_eq!(coverage(oldest.major(), oldest.minor() - 1), Coverage::OlderThanTested);
    assert_eq!(coverage(oldest.major(), oldest.minor()), Coverage::Tested);
    assert_eq!(coverage(latest.major(), latest.minor()), Coverage::Tested);
    assert_eq!(coverage(latest.major(), latest.minor() + 1), Coverage::NewerThanTested);
}

#[tokio::test]
async fn detect_keeps_the_version_the_caller_set_when_the_site_hides_its_own() {
    for release in supported() {
        let (client, _) = Replay::client(&recorded(&release.name)["status_show.hidden-version"]);
        let detected = client.detect().await.unwrap();
        assert_eq!(detected.endpoint().profile().version(), None);
        assert_eq!(detected.endpoint().profile().has_plugin("datastore"), Some(true));

        let by_hand = SiteProfile::builder().version(CkanVersion::new(2, 11, 0)).build();
        let detected = client.with_profile(by_hand).detect().await.unwrap();
        assert_eq!(detected.endpoint().profile().version(), Some(CkanVersion::new(2, 11, 0)));
        assert_eq!(detected.endpoint().profile().has_plugin("datastore"), Some(true));
    }
}

#[tokio::test]
async fn a_site_that_does_not_answer_with_its_status_is_not_detected() {
    let (client, _) = Replay::client(&recorded("2.12")["request.html-page"]);
    assert!(matches!(client.detect().await, Err(ClientError::Response(_))));
}

#[test]
fn help_show_returns_the_documentation_of_an_action() {
    for exchange in exchanges("help_show") {
        let text = replayed(&HelpShow::builder("status_show").build(), &exchange).unwrap();
        assert!(text.starts_with("Return a dictionary with information about the site's configuration."));
        // From 2.12 on, the lines of the text aren't indented.
        assert_eq!(text.contains("\n    :rtype"), exchange.release != "2.12");
    }
    for exchange in exchanges("help_show.plugin") {
        assert!(replayed(&HelpShow::builder("datapusher_hook").build(), &exchange).is_some());
    }
    for exchange in exchanges("help_show.not-found") {
        let refused = read(&HelpShow::builder("no_such_action").build(), &exchange);
        assert!(matches!(refused, Err(ResponseError::Action { error, .. }) if error.kind == ActionErrorKind::NotFound));
    }
}

#[test]
fn license_list_reads_the_list_of_ckan_whose_flags_are_texts() {
    for exchange in exchanges("license_list") {
        let licenses = replayed(&LicenseList::builder().build(), &exchange);
        assert_eq!(licenses.len(), exchange.response.success().as_array().unwrap().len());
        // CKAN's own list has every field, and no others.
        for license in &licenses {
            assert!(license.title.is_some() && license.url.is_some() && license.family.is_some() && license.maintainer.is_some());
            assert!(license.is_generic.is_some() && license.domain_content.is_some());
            assert!(license.domain_data.is_some() && license.domain_software.is_some());
            assert!(license.od_conformance.is_some() && license.osd_conformance.is_some());
            assert_eq!((license.status.as_deref(), license.other.is_empty()), (Some("active"), true));
        }
        let open = licenses.iter().find(|license| license.id.as_str() == "cc-by-sa").unwrap();
        assert_eq!((open.is_generic, open.domain_content), (Some(false), Some(true)));
        assert_eq!(open.od_conformance, Some(LicenseConformance::Approved));
        assert_eq!(open.osd_conformance, Some(LicenseConformance::NotReviewed));
    }
}

#[test]
fn license_list_reads_the_file_of_a_site_whatever_it_leaves_out() {
    for exchange in exchanges("license_list.from-file") {
        let licenses = replayed(&LicenseList::builder().build(), &exchange);
        let [open, bare, null] = licenses.as_slice() else {
            panic!("the file has three licenses");
        };
        assert_eq!((open.title.as_deref(), open.is_generic), (Some("Open example license"), Some(false)));
        assert_eq!(
            (open.domain_content, open.domain_data, open.domain_software),
            (Some(true), Some(true), Some(false))
        );
        assert_eq!(open.od_conformance, Some(LicenseConformance::Approved));
        assert_eq!(open.other.names().collect::<Vec<_>>(), ["date_created", "legacy_ids", "title_fr"]);
        for license in [bare, null] {
            assert_eq!((&license.title, &license.url, &license.status), (&None, &None, &None));
            assert_eq!((license.is_generic, &license.od_conformance, &license.osd_conformance), (None, &None, &None));
            assert!(license.other.is_empty());
        }
    }
    // CKAN itself can't work with a license that has no id.
    for exchange in exchanges("package_create.license-without-id") {
        assert_eq!(exchange.response.error_kind(), Some("Internal Server Error"));
    }
}

#[test]
fn the_settings_of_a_site_are_listed_shown_and_changed() {
    let description = ConfigOption::from("ckan.site_description");
    for exchange in exchanges("config_option_list") {
        assert!(replayed(&ConfigOptionList::builder().build(), &exchange).contains(&description));
    }
    for exchange in exchanges("config_option_show") {
        let value = replayed(&ConfigOptionShow::builder(&description).build(), &exchange).unwrap();
        assert_eq!(value.expose(), "Recorded");
    }
    for exchange in exchanges("config_option_update") {
        let update = ConfigOptionUpdate::builder().options([("ckan.site_description", "Recorded")]).build();
        let changed = replayed(&update, &exchange);
        assert_eq!(changed.keys().collect::<Vec<_>>(), [&description]);
        assert_eq!(changed[&description].as_ref().unwrap().expose(), "Recorded");
    }
    for exchange in exchanges("config_option_update.empty") {
        let update = ConfigOptionUpdate::builder()
            .options([("ckan.site_description", ""), ("ckan.site_logo", "")])
            .build();
        assert!(replayed(&update, &exchange).values().flatten().all(|value| value.expose().is_empty()));
    }
    // The option is gone in 2.11. On 2.10, the site returns its value as a number.
    for exchange in exchanges("config_option_update.homepage-style") {
        let update = ConfigOptionUpdate::builder().options([("ckan.homepage_style", "1")]).build();
        assert_request(&update, &exchange);
        match read(&update, &exchange) {
            Ok(changed) => assert_eq!(changed.result.values().flatten().next().unwrap().expose(), "1"),
            Err(error) => assert_ne!(exchange.release, "2.10", "{error:?}"),
        }
    }
}

#[test]
fn a_setting_that_cannot_be_changed_is_refused() {
    for exchange in exchanges("config_option_update.unknown") {
        let update = ConfigOptionUpdate::builder().options([("no.such.option", "x")]).build();
        assert_request(&update, &exchange);
        assert!(matches!(read(&update, &exchange), Err(ResponseError::Action { .. })));
    }
    for exchange in exchanges("config_option_show.unknown") {
        let show = ConfigOptionShow::builder("no.such.option").build();
        assert_request(&show, &exchange);
        assert!(matches!(read(&show, &exchange), Err(ResponseError::Action { .. })));
    }
}

#[test]
fn a_logo_is_uploaded_only_from_2_12_and_an_empty_text_removes_it() {
    let logo = ConfigOption::from("ckan.site_logo");
    let update = ConfigOptionUpdate::builder().logo_upload(image()).build();
    for release in supported() {
        let exchange = &recorded(&release.name)["config_option_update.upload"];
        if release.name == "2.12" {
            let changed = replayed(&update, exchange);
            assert!(changed[&logo].as_ref().unwrap().expose().ends_with("logo.png"));
        } else {
            let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap());
            let known = endpoint.profile(profile(&release)).build().unwrap().request(&update);
            assert!(matches!(known, Err(RequestError::Unsupported(Unsupported::OlderRelease { .. }))));
            assert_eq!(exchange.response.error_kind(), Some("Validation Error"));
        }
    }
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).build().unwrap();
    assert!(endpoint.request(&update).is_ok(), "an older site refuses the logo with a clear error");

    let show = ConfigOptionShow::builder(&logo).build();
    let value = |name: &str| {
        let recorded = exchanges(name).pop().unwrap();
        replayed(&show, &recorded).unwrap().expose().to_owned()
    };
    assert!(value("config_option_show.logo").starts_with("http://localhost:15512/"));
    // `clear_logo_upload` does nothing, so the crate doesn't offer it.
    assert_eq!(value("config_option_show.after-clear-logo"), value("config_option_show.logo"));
    assert_eq!(value("config_option_show.empty"), "");
}

#[test]
fn the_value_of_a_setting_is_not_shown() {
    let update = ConfigOptionUpdate::builder().options([("ckan.site_title", "hunter2")]).build();
    assert!(!format!("{update:?}").contains("hunter2"));
    for exchange in exchanges("config_option_show") {
        let shown = read(&ConfigOptionShow::builder("ckan.site_description").build(), &exchange).unwrap();
        assert!(!format!("{shown:?}").contains("Recorded"));
    }
    for exchange in exchanges("config_option_update") {
        let changed = read(&ConfigOptionUpdate::builder().build(), &exchange).unwrap();
        assert!(!format!("{changed:?}").contains("Recorded"));
    }
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).build().unwrap();
    let twice = ConfigOptionUpdate::builder().options([("ckan.site_title", "hunter2"), ("ckan.site_title", "hunter3")]);
    let error = endpoint.request(&twice.build()).unwrap_err();
    assert!(matches!(error, RequestError::Arguments(_)));
    assert!(!format!("{error:?}").contains("hunter"));
}

// No site can give us these to record: every action that ships with CKAN has documentation, and every one of its own
// settings has a value.
#[test]
fn an_action_without_documentation_and_a_setting_without_a_value_are_none() {
    let null = || "null".parse::<RawJson>().unwrap();
    assert_eq!(HelpShow::builder("harvest_source_list").build().read(null()).unwrap(), None);
    assert_eq!(ConfigOptionShow::builder("ckan.harvest.key").build().read(null()).unwrap(), None);
}
