//! A test site, called through the crate's own client.

use crate::release::{Release, in_repository, supported};
use ckan::{
    client::{Client, ClientError, ReqwestError, ReqwestTransport},
    http::{
        SiteProfile,
        operation::{ActionName, Arguments, ArgumentsError, Operation},
    },
    model::{DatasetChanges, RawJson, ShapeError},
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    env,
    fs,
    sync::atomic::{AtomicU32, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

/// The user the site was set up with, who's a sysadmin.
pub(crate) const SITE_ADMIN: &str = "site-admin";

/// What the seed wrote down about a site.
#[derive(Debug, Deserialize)]
struct Seeded {
    /// A token for each user, by the user's name.
    tokens: BTreeMap<String, String>,
    /// The ids of the seeded dataset's resources, by name.
    resources: BTreeMap<String, String>,
}

/// A running site with one release.
#[derive(Debug)]
pub(crate) struct Site {
    pub(crate) release: Release,
    seeded: Seeded,
}

/// A call to any action, with JSON for its arguments and its result.
#[derive(Debug)]
pub(crate) struct AnyAction {
    name: &'static str,
    arguments: Value,
}

impl AnyAction {
    /// A call to the action `name`.
    pub(crate) const fn new(name: &'static str, arguments: Value) -> AnyAction {
        AnyAction { name, arguments }
    }
}

impl Operation for AnyAction {
    type Output = Value;

    fn action(&self) -> ActionName {
        ActionName::from_static(self.name)
    }

    fn arguments(&self, _: &SiteProfile) -> Result<Arguments, ArgumentsError> {
        Arguments::try_new(&self.arguments)
    }

    fn read(&self, result: RawJson) -> Result<Value, ShapeError> {
        result.read()
    }
}

/// A transport that opens a connection for each request. The test sites' server closes a connection after one answer
/// without saying so, and a second request on it can then fail.
pub(crate) fn transport() -> ReqwestTransport {
    ReqwestTransport::try_new(reqwest::Client::builder().pool_max_idle_per_host(0)).unwrap()
}

/// A name for a record that no other test and no earlier run uses.
pub(crate) fn unused_name(label: &str) -> String {
    static USED: AtomicU32 = AtomicU32::new(0);
    let started = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    format!("live-{label}-{started:x}-{}", USED.fetch_add(1, Ordering::Relaxed))
}

/// A UUID that no other test and no earlier run uses.
pub(crate) fn unused_id() -> String {
    static USED: AtomicU32 = AtomicU32::new(0);
    let started = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() & 0xffff_ffff_ffff;
    format!("{:08x}-1a2b-4c3d-8e4f-{started:012x}", USED.fetch_add(1, Ordering::Relaxed))
}

/// A sysadmin's client, which knows the site's release and plugins.
pub(crate) async fn admin(site: &Site) -> Client<ReqwestTransport> {
    site.client(SITE_ADMIN).detect().await.unwrap()
}

/// Makes sure that CKAN finds the dataset in its search index, for a test of what happens when the index is behind.
///
/// CKAN only takes a dataset from the index if the time of its last change is the same there. The index leaves out the
/// fraction of a second when it has no milliseconds, so after one change in a thousand the times differ, and CKAN reads
/// the database. Such a dataset is changed again.
pub(crate) async fn find_in_index(client: &Client<ReqwestTransport>, dataset: &str) {
    let datasets = client.datasets();
    while datasets.show(dataset).send().await.unwrap().metadata_modified.subsec_nanosecond() < 1_000_000 {
        let changes = DatasetChanges::builder().version(unused_id()).build().unwrap();
        datasets.patch(dataset, &changes).send().await.unwrap();
    }
}

/// Every test site that runs, oldest release first: all of them, or the ones that `CKAN_LIVE_RELEASES` names.
pub(crate) fn sites() -> Vec<Site> {
    let chosen = env::var("CKAN_LIVE_RELEASES").ok().filter(|names| !names.is_empty());
    let is_chosen = |release: &Release| chosen.as_ref().is_none_or(|names| names.split(',').any(|name| name == release.name));
    let sites: Vec<Site> = supported().into_iter().filter(is_chosen).map(seeded).collect();
    assert!(!sites.is_empty(), "no supported release is one of {chosen:?}");
    sites
}

/// The site of a release, as the seed left it.
fn seeded(release: Release) -> Site {
    let state = in_repository("target/sites").join(format!("{}.json", release.name));
    let text = fs::read_to_string(state).expect("the site is up: bash tests/live/sites.sh up");
    Site {
        release,
        seeded: serde_json::from_str(&text).expect("the seed wrote the tokens and the resources"),
    }
}

impl Site {
    /// The site's users.
    pub(crate) fn users(&self) -> impl Iterator<Item = &str> {
        self.seeded.tokens.keys().map(String::as_str)
    }

    /// The names and ids of the seeded dataset's resources.
    pub(crate) fn resources(&self) -> impl Iterator<Item = (&str, &str)> {
        self.seeded.resources.iter().map(|(name, id)| (name.as_str(), id.as_str()))
    }

    /// The site's address.
    pub(crate) fn address(&self) -> String {
        format!("http://localhost:{}", self.release.port)
    }

    /// A user's token.
    pub(crate) fn token(&self, user: &str) -> &str {
        &self.seeded.tokens[user]
    }

    /// An anonymous client, which knows nothing about the site.
    pub(crate) fn anonymous(&self) -> Client<ReqwestTransport> {
        Client::builder()
            .base_url(self.address().parse().unwrap())
            .transport(transport())
            .build()
            .unwrap()
    }

    /// A user's client, which knows nothing about the site.
    pub(crate) fn client(&self, user: &str) -> Client<ReqwestTransport> {
        self.anonymous().with_token(self.token(user).parse().unwrap())
    }

    /// The result of an anonymous call that has to succeed.
    pub(crate) async fn result(&self, action: &'static str, arguments: Value) -> Value {
        let result: Result<Value, ClientError<ReqwestError>> = self.anonymous().send(&AnyAction::new(action, arguments)).await;
        result.unwrap_or_else(|error| panic!("{action} on {}: {error:?}", self.release.name))
    }
}
