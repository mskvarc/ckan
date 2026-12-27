//! Searches a portal's datasets: the best matches, the number of datasets per organization, and a walk through all of
//! them.
//!
//! `cargo run --example search -- https://data.example.org "air quality"`

use anyhow::Context;
use ckan::{
    client::{Client, ReqwestTransport},
    query::solr::{field, text},
};
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut arguments = env::args().skip(1);
    let address = arguments.next().context("give the address of a portal")?;
    let words = arguments.next().unwrap_or_default();
    let client = Client::builder()
        .base_url(address.parse()?)
        .transport(ReqwestTransport::try_default()?)
        .build()?;
    let datasets = client.datasets();

    // The user's text is escaped, so a colon or a bracket in it doesn't change the query.
    let query = text(&words);
    let found = datasets.search().q(query.clone()).rows(5).facet_field(["organization"]).send().await?;
    println!("{} datasets match {words:?}, the best are:", found.count);
    for dataset in &found.results {
        println!(
            "  {} ({} resources)",
            dataset.title.as_deref().unwrap_or(dataset.name.as_str()),
            dataset.num_resources
        );
    }
    for (_, facet) in found.search_facets.iter() {
        for item in &facet.items {
            println!("  {} are of {}", item.count, item.display_name.as_deref().unwrap_or(&item.name));
        }
    }

    let tables = field("res_format").any_of(["CSV", "XLSX"]);
    let mut pages = datasets.search().q(query).fq_list([tables]).rows(100).pages();
    let mut size = 0;
    while let Some(page) = pages.next().await {
        let resources = page?.results.into_iter().flat_map(|dataset| dataset.resources);
        size += resources.filter_map(|resource| resource.size).sum::<i64>();
    }
    println!("those with a table say that their files have {size} bytes");
    Ok(())
}
