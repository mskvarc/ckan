//! The supported releases, as `tests/releases.toml` lists them.

use serde::Deserialize;
use std::{
    env,
    fs,
    path::{Path, PathBuf},
};

/// A supported release, and the test site that runs it.
#[derive(Debug, Deserialize)]
pub(crate) struct Release {
    pub(crate) name: String,
    pub(crate) version: String,
    pub(crate) port: u16,
    pub(crate) plugins: Vec<String>,
}

#[derive(Deserialize)]
struct Releases {
    release: Vec<Release>,
}

/// A path below the repository's root.
pub(crate) fn in_repository(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// Every supported release, oldest first.
pub(crate) fn supported() -> Vec<Release> {
    let text = fs::read_to_string(in_repository("tests/releases.toml")).expect("tests/releases.toml is readable");
    toml::from_str::<Releases>(&text).expect("tests/releases.toml lists the releases").release
}
