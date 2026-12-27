use crate::{
    http::{
        Coverage,
        SiteProfile,
        Unsupported,
        operation::{CallPart, Requirement, SiteReaction},
    },
    model::{CkanVersion, RawJson, SiteStatus},
};

/// The release the table asks for.
const NEEDED: CkanVersion = CkanVersion::new(2, 12, 0);

/// The outcome of checking a profile.
#[derive(Debug, PartialEq, Eq)]
enum Verdict {
    Sent,
    OlderRelease,
    UnknownRelease,
    UnknownSpelling,
    MissingPlugin,
    UnknownPlugins,
}

use Verdict::{MissingPlugin, OlderRelease, Sent, UnknownPlugins, UnknownRelease, UnknownSpelling};

fn verdict(profile: &SiteProfile, requirement: &Requirement) -> Verdict {
    match profile.check(requirement) {
        Ok(()) => Sent,
        Err(Unsupported::OlderRelease { .. }) => OlderRelease,
        Err(Unsupported::UnknownRelease { .. }) => UnknownRelease,
        Err(Unsupported::UnknownSpelling { .. }) => UnknownSpelling,
        Err(Unsupported::MissingPlugin { .. }) => MissingPlugin,
        Err(Unsupported::UnknownPlugins { .. }) => UnknownPlugins,
    }
}

fn running(major: u16, minor: u16, patch: u16) -> SiteProfile {
    SiteProfile::builder().version(CkanVersion::new(major, minor, patch)).build()
}

fn having(plugins: &[&str]) -> SiteProfile {
    SiteProfile::builder().plugins(plugins.iter().copied()).build()
}

#[test]
fn a_release_is_compared_for_every_kind_of_site_and_reaction() {
    let table = [
        ("much older", running(2, 9, 11), OlderRelease, OlderRelease),
        ("older", running(2, 11, 8), OlderRelease, OlderRelease),
        ("equal", running(2, 12, 0), Sent, Sent),
        ("a later patch", running(2, 12, 2), Sent, Sent),
        ("newer", running(2, 13, 0), Sent, Sent),
        ("the next major", running(3, 0, 0), Sent, Sent),
        ("unknown", SiteProfile::unknown(), Sent, UnknownRelease),
        ("unknown, with known plugins", having(&["datastore"]), Sent, UnknownRelease),
    ];
    for (site, profile, refused, misread) in table {
        assert_eq!(
            verdict(&profile, &Requirement::since(NEEDED, SiteReaction::Refuses)),
            refused,
            "{site}, refused"
        );
        assert_eq!(
            verdict(&profile, &Requirement::since(NEEDED, SiteReaction::Misreads)),
            misread,
            "{site}, misread"
        );
        assert_eq!(verdict(&profile, &Requirement::any()), Sent, "{site}, anything");
    }
}

#[test]
fn a_call_that_each_release_wants_written_differently_needs_a_known_one() {
    for (profile, expected) in [
        (running(2, 9, 11), Sent),
        (running(2, 12, 2), Sent),
        (SiteProfile::unknown(), UnknownSpelling),
        (having(&["datastore"]), UnknownSpelling),
    ] {
        assert_eq!(verdict(&profile, &Requirement::known_release()), expected);
    }
}

#[test]
fn a_plugin_is_looked_up_for_every_kind_of_site_and_reaction() {
    let table = [
        ("present", having(&["activity", "datastore"]), Sent, Sent),
        ("absent", having(&["activity"]), MissingPlugin, MissingPlugin),
        ("no plugins at all", having(&[]), MissingPlugin, MissingPlugin),
        ("unknown", SiteProfile::unknown(), Sent, UnknownPlugins),
        ("unknown, on a known release", running(2, 12, 2), Sent, UnknownPlugins),
    ];
    for (site, profile, refused, misread) in table {
        let needs = |reaction| Requirement::plugin("datastore", reaction);
        assert_eq!(verdict(&profile, &needs(SiteReaction::Refuses)), refused, "{site}, refused");
        assert_eq!(verdict(&profile, &needs(SiteReaction::Misreads)), misread, "{site}, misread");
    }
}

#[test]
fn everything_a_call_needs_is_checked_in_order() {
    let requirement = Requirement::plugin("datastore", SiteReaction::Refuses)
        .and(Requirement::since(CkanVersion::new(2, 11, 0), SiteReaction::Misreads).of_argument("delete_fields"))
        .and(Requirement::since(NEEDED, SiteReaction::Refuses).of_argument("include_next_page"))
        .and(None);
    let site = |version: CkanVersion, plugins: &[&str]| SiteProfile::builder().version(version).plugins(plugins.iter().copied()).build();
    let checked = |profile: SiteProfile| profile.check(&requirement).map_err(|unsupported| unsupported.to_string());

    assert_eq!(checked(site(CkanVersion::new(2, 12, 2), &["datastore"])), Ok(()));
    assert_eq!(
        checked(site(CkanVersion::new(2, 10, 4), &[])),
        Err("the action needs the plugin `datastore`, which the site does not have".to_owned())
    );
    assert_eq!(
        checked(site(CkanVersion::new(2, 10, 4), &["datastore"])),
        Err("the argument `delete_fields` needs CKAN 2.11.0, and the site runs 2.10.4".to_owned())
    );
    assert_eq!(
        checked(site(CkanVersion::new(2, 11, 8), &["datastore"])),
        Err("the argument `include_next_page` needs CKAN 2.12.0, and the site runs 2.11.8".to_owned())
    );
    assert_eq!(
        checked(having(&["datastore"])),
        Err("the argument `delete_fields` needs CKAN 2.11.0, an older site misreads it, and the release of the site is not known".to_owned())
    );
}

#[test]
fn an_argument_of_a_plugin_that_core_ignores_is_not_sent_when_the_plugins_are_unknown() {
    let expiry = Requirement::plugin("expire_api_token", SiteReaction::Misreads).of_argument("expires_in");
    assert_eq!(
        SiteProfile::unknown().check(&expiry),
        Err(Unsupported::UnknownPlugins {
            part: CallPart::Argument("expires_in".into()),
            plugin: "expire_api_token".into(),
        })
    );
}

#[test]
fn a_status_updates_what_it_says_and_leaves_what_it_does_not() {
    let status = |members: &str| -> SiteStatus {
        let text = format!(
            r#"{{"site_title": "", "site_description": "", "site_url": "https://data.example.org",
                "locale_default": "en"{members}}}"#
        );
        text.parse::<RawJson>().unwrap().read().unwrap()
    };
    let by_hand = SiteProfile::builder().version(CkanVersion::new(2, 11, 0)).plugins(["harvest"]).build();

    let hidden_version = by_hand.updated_from(&status(r#", "extensions": ["activity"]"#));
    assert_eq!(hidden_version.version(), Some(CkanVersion::new(2, 11, 0)));
    assert_eq!(
        (hidden_version.has_plugin("activity"), hidden_version.has_plugin("harvest")),
        (Some(true), Some(false))
    );

    let hidden_plugins = by_hand.updated_from(&status(r#", "ckan_version": "2.12.2""#));
    assert_eq!(hidden_plugins.version(), Some(CkanVersion::new(2, 12, 2)));
    assert_eq!(hidden_plugins.plugins(), by_hand.plugins());
    assert_eq!(by_hand.updated_from(&status(r#", "extensions": []"#)).has_plugin("harvest"), Some(false));

    assert_eq!(by_hand.updated_from(&status("")), by_hand);
    assert_eq!(SiteProfile::unknown().updated_from(&status("")), SiteProfile::unknown());
    let unreadable = SiteProfile::unknown().updated_from(&status(r#", "ckan_version": "our-fork""#));
    assert_eq!(unreadable.version(), None);
}

#[test]
fn coverage_changes_at_the_first_patch_of_a_release() {
    let table = [
        (running(2, 9, 99), Coverage::OlderThanTested),
        (running(2, 10, 0), Coverage::Tested),
        (running(2, 12, 99), Coverage::Tested),
        (running(2, 13, 0), Coverage::NewerThanTested),
        (having(&["activity"]), Coverage::Unknown),
    ];
    for (profile, coverage) in table {
        assert_eq!(profile.coverage(), coverage, "{profile:?}");
    }
}
