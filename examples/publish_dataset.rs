//! Publishes a dataset with a link and an uploaded file, using a sysadmin's token, then purges it again.
//!
//! `CKAN_API_TOKEN=... cargo run --example publish_dataset -- https://data.example.org environment-agency`

use anyhow::Context;
use ckan::{
    client::{Client, ReqwestTransport},
    http::{ActionErrorKind, Upload},
    model::{DatasetDraft, ResourceDraft},
};
use std::env;

const NAME: &str = "example-air-quality-2025";
const READINGS: &str = "station,measured,NO2\nEast,2025-01-31T12:00:00,21.5\nWest,2025-01-31T12:00:00,18.0\n";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut arguments = env::args().skip(1);
    let address = arguments.next().context("give the address of a portal")?;
    let organization = arguments.next().context("give the name of an organization")?;
    let client = Client::builder()
        .base_url(address.parse()?)
        .token(env::var("CKAN_API_TOKEN").context("set CKAN_API_TOKEN")?.parse()?)
        .transport(ReqwestTransport::try_default()?)
        .build()?;
    let datasets = client.datasets();

    // An earlier run may have left the dataset behind.
    match datasets.purge(NAME).send().await {
        Ok(()) => println!("purged what an earlier run left"),
        Err(error) if error.kind() == Some(&ActionErrorKind::NotFound) => {}
        Err(error) => return Err(error.into()),
    }

    let draft = DatasetDraft::builder()
        .name(NAME)
        .title("Air quality 2025")
        .notes("Hourly means of all stations.")
        .owner_org(organization)
        .license_id("cc-by")
        .tags(["air", "water quality"])
        .extras([("frequency", "hourly")])
        .build()?;
    let method = ResourceDraft::builder()
        .name("Method")
        .url("https://example.org/method.html")
        .format("HTML")
        .build();
    let created = datasets.create(&draft).resources([method]).send().await?;
    println!("created {} with the license {:?}", created.name, created.license_title);

    let readings = ResourceDraft::builder().name("Readings").description("One line for each hour.").build();
    let uploaded = client
        .resources()
        .create(&created.id, &readings)
        .upload(Upload::new("readings.csv", READINGS))
        .send()
        .await?;
    println!("uploaded {} as {}, {:?} bytes", uploaded.url, uploaded.format, uploaded.size);

    let shown = datasets.show(NAME).send().await?;
    for resource in &shown.resources {
        println!("  {:?} at {}", resource.name.as_deref().unwrap_or_default(), resource.url);
    }

    datasets.purge(NAME).send().await?;
    println!("purged {NAME}");
    Ok(())
}
