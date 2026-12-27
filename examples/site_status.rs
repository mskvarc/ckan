//! Shows what a portal says about itself, and what the client makes of its release.
//!
//! `cargo run --example site_status -- https://data.example.org`

use anyhow::Context;
use ckan::{
    client::{Client, ReqwestTransport},
    http::Coverage,
};
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let address = env::args().nth(1).context("give the address of a portal")?;
    let client = Client::builder()
        .base_url(address.parse()?)
        .transport(ReqwestTransport::try_default()?)
        .build()?;

    let status = client.site().status_show().send().await?;
    println!("{} at {}", status.site_title, status.site_url);
    match &status.extensions {
        Some(plugins) => plugins.iter().for_each(|plugin| println!("  has the plugin {plugin}")),
        None => println!("  hides its plugins"),
    }

    let client = client.detect().await?;
    let profile = client.endpoint().profile();
    match profile.version() {
        Some(version) => println!("runs CKAN {version}"),
        None => println!("hides its version"),
    }
    match profile.coverage() {
        Coverage::Tested => println!("the crate is tested with this release"),
        Coverage::OlderThanTested | Coverage::NewerThanTested => println!("the crate is not tested with this release"),
        Coverage::Unknown => println!("a call that an older release would misread is not sent"),
    }
    Ok(())
}
