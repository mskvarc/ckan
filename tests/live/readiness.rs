//! Checks the sites for what the other live tests and the recorded answers expect.

use crate::{
    release::in_repository,
    site::{AnyAction, SITE_ADMIN, Site, sites},
};
use ckan::http::ActionErrorKind;
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs};

/// The actions found in the source of the site's release.
fn listed_actions(site: &Site) -> BTreeSet<String> {
    let text = fs::read_to_string(in_repository("tests/surface").join(format!("{}.json", site.release.name))).unwrap();
    serde_json::from_str::<Value>(&text).unwrap()["actions"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn each_site_has_exactly_the_actions_of_its_list() {
    let sites = sites();
    let everything: BTreeSet<String> = sites.iter().flat_map(listed_actions).collect();
    for site in &sites {
        let client = site.anonymous();
        let mut found = BTreeSet::new();
        for name in &everything {
            match client.send(&AnyAction::new("help_show", json!({ "name": name }))).await {
                Ok(_) => {
                    found.insert(name.clone());
                }
                Err(error) => assert_eq!(error.kind(), Some(&ActionErrorKind::NotFound), "{name}: {error:?}"),
            }
        }
        assert_eq!(found, listed_actions(site), "release {}", site.release.name);
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn each_site_has_its_seeded_records() {
    for site in sites() {
        let dataset = site.result("package_show", json!({ "id": "seeded-dataset" })).await;
        let found: BTreeSet<&str> = dataset["resources"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|resource| resource["id"].as_str())
            .collect();
        assert_eq!(found, site.resources().map(|(_, id)| id).collect());
        for (name, action) in [
            ("seeded-group", "group_show"),
            ("seeded-organization", "organization_show"),
            ("seeded-vocabulary", "vocabulary_show"),
        ] {
            assert_eq!(site.result(action, json!({ "id": name })).await["name"], name);
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn each_token_of_the_seed_is_that_of_its_user() {
    for site in sites() {
        for user in site.users() {
            let shown = site.client(user).send(&AnyAction::new("user_show", json!({}))).await.unwrap();
            assert_eq!(shown["name"], user);
            assert_eq!(shown["sysadmin"], user == SITE_ADMIN);
        }
    }
}
