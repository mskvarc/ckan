//! The generated action lists, and the list we keep by hand of what gets no operation.

use crate::release::{in_repository, supported};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

/// One release's actions, as the generator read them from its source.
#[derive(Debug, Deserialize)]
pub(crate) struct ActionList {
    pub(crate) release: String,
    pub(crate) version: String,
    pub(crate) tag: String,
    pub(crate) actions: BTreeMap<String, Action>,
}

/// One action of a release.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct Action {
    /// The bundled plugin that defines it, or `None` if the action is part of CKAN's core.
    pub(crate) plugin: Option<String>,
    /// The arguments it takes. A name that ends in `__` stands for every name that starts with it.
    #[serde(deserialize_with = "names")]
    pub(crate) arguments: BTreeSet<String>,
}

/// What the operations leave out, each with a reason.
#[derive(Debug, Default, Deserialize)]
pub(crate) struct Excluded {
    pub(crate) actions: BTreeMap<String, String>,
    pub(crate) arguments: Vec<ArgumentsOf>,
    /// Arguments an action takes but the generator doesn't find, because CKAN doesn't name them in its schema or in the
    /// list of arguments in its documentation.
    #[serde(default)]
    pub(crate) unlisted: Vec<ArgumentsOf>,
}

/// Arguments that several actions share, with a remark about them.
#[derive(Debug, Deserialize)]
pub(crate) struct ArgumentsOf {
    pub(crate) actions: Vec<String>,
    pub(crate) names: Vec<String>,
    pub(crate) reason: String,
}

/// Reads the names of an object's members, without their values.
fn names<'de, D: Deserializer<'de>>(object: D) -> Result<BTreeSet<String>, D::Error> {
    Map::<String, Value>::deserialize(object).map(|members| members.into_iter().map(|(name, _)| name).collect())
}

fn read(path: &str) -> String {
    fs::read_to_string(in_repository(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The action list of every supported release, oldest first.
pub(crate) fn action_lists() -> Vec<ActionList> {
    let lists = supported().into_iter().map(|release| read(&format!("tests/surface/{}.json", release.name)));
    lists
        .map(|text| serde_json::from_str(&text).expect("an action list has the shape the generator writes"))
        .collect()
}

/// The actions and arguments the operations leave out.
pub(crate) fn excluded() -> Excluded {
    toml::from_str(&read("tests/surface/excluded.toml")).expect("excluded.toml has a table of actions and a list of arguments")
}

#[test]
fn each_list_is_of_the_version_its_release_names() {
    let releases = supported();
    let lists = action_lists();
    assert_eq!(lists.len(), releases.len());
    for (list, release) in lists.iter().zip(&releases) {
        assert_eq!(list.release, release.name);
        assert_eq!(list.version, release.version);
        assert_eq!(list.tag, format!("ckan-{}", release.version));
    }
}

#[test]
fn each_action_of_a_plugin_belongs_to_one_the_test_site_runs() {
    for (list, release) in action_lists().iter().zip(supported()) {
        for (name, action) in &list.actions {
            if let Some(plugin) = &action.plugin {
                assert!(release.plugins.contains(plugin), "{name} of {} needs the plugin {plugin}", release.name);
            }
        }
    }
}

#[test]
fn the_releases_have_173_actions_of_which_170_get_an_operation() {
    let lists = action_lists();
    let names: BTreeSet<&String> = lists.iter().flat_map(|list| list.actions.keys()).collect();
    assert_eq!(names.len(), 173);
    let excluded = excluded();
    assert_eq!(names.iter().filter(|name| !excluded.actions.contains_key(name.as_str())).count(), 170);
}

#[test]
fn each_test_site_has_a_port_of_its_own() {
    let ports: BTreeSet<u16> = supported().iter().map(|release| release.port).collect();
    assert_eq!(ports.len(), supported().len());
}
