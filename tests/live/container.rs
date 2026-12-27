//! A site's container, for things no call of the Action API can do.

use crate::site::Site;
use std::process::Command;

/// Where the default storage of a 2.12 site is, as `tests/releases.toml` sets it.
const STORAGE: &str = "/var/lib/ckan/files";

/// Runs a command in a site's container.
fn run(site: &Site, command: &[&str]) {
    let container = format!("ckan-client-sites-site-{}-1", site.release.name.replace('.', "-"));
    let output = Command::new("docker").args(["exec", &container]).args(command).output().unwrap();
    assert!(output.status.success(), "{command:?} in {container}: {output:?}");
}

/// Puts a job that does nothing into each of the queues. The test sites run no worker, so it stays there.
pub(crate) fn put_jobs(site: &Site, queues: &[&str]) {
    run(site, &[&["ckan", "jobs", "test"], queues].concat());
}

/// Does the jobs waiting in a queue.
pub(crate) fn do_jobs(site: &Site, queue: &str) {
    run(site, &["ckan", "jobs", "worker", "--burst", queue]);
}

/// Puts a one-line file into the default storage, without CKAN knowing about it.
pub(crate) fn put_file(site: &Site, location: &str) {
    run(site, &["sh", "-c", &format!("echo untracked > '{STORAGE}/{location}'")]);
}
