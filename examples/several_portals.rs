//! Asks several portals at the same time, each of which may run a different CKAN release.
//!
//! `cargo run --example several_portals -- https://data.example.org https://opendata.example.net`

use ckan::{
    client::{Client, ReqwestTransport},
    http::{
        SiteProfile,
        operation::{Operation, PackageUpdate},
    },
    model::{DatasetDraft, Resources},
    query::solr::field,
};
use std::env;
use tokio::task::JoinSet;

/// Whether the client may send an update that leaves the resources as they are.
fn keeps_resources(site: &SiteProfile) -> anyhow::Result<bool> {
    let draft = DatasetDraft::builder().name("air-quality-2025").build()?;
    let update = PackageUpdate::builder("air-quality-2025", &draft).resources(Resources::Keep).build();
    Ok(site.check(&update.requirement()).is_ok())
}

async fn ask(address: String, transport: ReqwestTransport) -> anyhow::Result<String> {
    let client = Client::builder().base_url(address.parse()?).transport(transport).build()?;
    let client = client.detect().await?;
    let tables = client.datasets().search().q(field("res_format").is("CSV")).rows(0).send().await?;
    let site = client.endpoint().profile();
    let release = site
        .version()
        .map_or_else(|| "a release it does not tell".to_owned(), |version| format!("CKAN {version}"));
    let update = if keeps_resources(site)? { "can" } else { "cannot" };
    Ok(format!(
        "{address} runs {release} and has {} datasets with CSV, an update {update} keep the resources",
        tables.count
    ))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // They all use one transport, whose clones share its connections.
    let transport = ReqwestTransport::try_default()?;
    let mut portals = JoinSet::new();
    for address in env::args().skip(1) {
        portals.spawn(ask(address, transport.clone()));
    }
    while let Some(asked) = portals.join_next().await {
        match asked? {
            Ok(line) => println!("{line}"),
            Err(error) => println!("a portal did not answer: {error:#}"),
        }
    }
    Ok(())
}
