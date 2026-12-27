//! Writes a `DataStore` table and queries it, using a sysadmin's token, then purges its dataset again.
//!
//! `CKAN_API_TOKEN=... cargo run --example datastore -- https://data.example.org environment-agency`

use anyhow::Context;
use ckan::{
    client::{Client, ReqwestTransport},
    http::ActionErrorKind,
    model::{DatasetDraft, FieldDraft, FieldInfo, FieldType, Record, TableResourceDraft},
    query::{filter::field, sort::Order},
};
use jiff::civil::{DateTime, date};
use serde::{Deserialize, Serialize};
use std::env;

const NAME: &str = "example-readings";

#[derive(Debug, Serialize, Deserialize)]
struct Reading {
    station: String,
    measured: DateTime,
    #[serde(rename = "NO2")]
    no2: f64,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut arguments = env::args().skip(1);
    let address = arguments.next().context("give the address of a portal")?;
    let organization = arguments.next().context("give the name of an organization")?;
    let client = Client::builder()
        .base_url(address.parse()?)
        .token(env::var("CKAN_API_TOKEN").context("set CKAN_API_TOKEN")?.parse()?)
        .transport(ReqwestTransport::try_default()?)
        .build()?
        .detect()
        .await?;
    let datasets = client.datasets();
    let datastore = client.datastore();

    // An earlier run may have left the dataset behind.
    match datasets.purge(NAME).send().await {
        Ok(()) => println!("purged what an earlier run left"),
        Err(error) if error.kind() == Some(&ActionErrorKind::NotFound) => {}
        Err(error) => return Err(error.into()),
    }
    let draft = DatasetDraft::builder().name(NAME).title("Readings").owner_org(organization).build()?;
    datasets.create(&draft).send().await?;

    let resource = TableResourceDraft::builder(NAME).name("Readings").build();
    let unit = FieldInfo::builder().label("Nitrogen dioxide").notes("In µg/m³.").build();
    let table = datastore
        .create_with_resource(&resource)
        .fields([
            FieldDraft::builder("station").field_type(FieldType::Text).build()?,
            FieldDraft::builder("measured").field_type(FieldType::Timestamp).build()?,
            FieldDraft::builder("NO2").field_type(FieldType::Numeric).info(unit).build()?,
        ])
        .primary_key(["station", "measured"])
        .send()
        .await?;
    let table = table.resource_id;
    println!("created the table {table}");

    let readings = (0..48).map(|hour| Reading {
        station: if hour % 2 == 0 { "East" } else { "West" }.to_owned(),
        measured: date(2025, 1, 1 + hour / 24).at(hour % 24, 0, 0, 0),
        no2: 18.0 + f64::from(hour) / 4.0,
    });
    let records = readings.map(|reading| Record::try_new(&reading)).collect::<Result<Vec<_>, _>>()?;
    datastore.upsert(&table, records).send().await?;

    let highest = datastore
        .search(&table)
        .filters(field("station").is("East"))
        .fields(["station", "measured", "NO2"])
        .sort([Order::descending("NO2")])
        .limit(3)
        .send()
        .await?;
    println!("{:?} readings of East, the highest are:", highest.total);
    for record in &highest.records {
        let reading: Reading = record.read()?;
        println!("  {} at {}", reading.no2, reading.measured);
    }

    // A comparison like this needs CKAN 2.12. An older site would fail on it, so the client doesn't send it there.
    match datastore.search(&table).filters(field("NO2").gte(25)).send().await {
        Ok(found) => println!("{:?} readings of 25 or more", found.total),
        Err(error) => println!("not searched: {:#}", anyhow::Error::from(error)),
    }

    let all = datastore.search(&table).limit(10).pages().try_collect().await?;
    println!("{} records in pages of 10", all.len());

    // Deleting some records and dropping the table are two different calls.
    datastore.delete_records(&table, field("station").is("West")).send().await?;
    println!("{:?} records are left", datastore.search(&table).send().await?.total);
    datastore.drop_table(&table).send().await?;

    datasets.purge(NAME).send().await?;
    println!("purged {NAME}");
    Ok(())
}
