//! Downloads the first file of a dataset piece by piece, so it's never in memory as a whole.
//!
//! `cargo run --example download -- https://data.example.org air-quality-2025 readings.csv`

use anyhow::Context;
use ckan::client::{Client, ReqwestTransport};
use std::{env, fs::File, io::Write};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut arguments = env::args().skip(1);
    let address = arguments.next().context("give the address of a portal")?;
    let dataset = arguments.next().context("give the name of a dataset")?;
    let target = arguments.next().context("give the file to write")?;
    let client = Client::builder()
        .base_url(address.parse()?)
        .transport(ReqwestTransport::try_default()?)
        .build()?;

    let dataset = client.datasets().show(dataset).send().await?;
    let resource = dataset
        .resources
        .iter()
        .find(|resource| resource.url_type.as_ref().is_some_and(|url_type| url_type.as_str() == "upload"))
        .context("no resource of the dataset is an uploaded file")?;

    let mut stream = client.resources().download(&dataset.id, &resource.id).stream().await?;
    println!("{} has {:?} bytes", resource.url, stream.remaining());
    let mut file = File::create(&target)?;
    let mut written = 0;
    while let Some(piece) = stream.next().await {
        let piece = piece?;
        file.write_all(&piece)?;
        written += piece.len();
    }
    println!("wrote {written} bytes to {target}");
    Ok(())
}
