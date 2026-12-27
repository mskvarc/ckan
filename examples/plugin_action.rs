//! Calls an action the crate doesn't know, `harvest_source_list` from the `harvest` plugin, by defining an operation
//! for it.
//!
//! `cargo run --example plugin_action -- https://data.example.org`

use anyhow::Context;
use ckan::{
    client::{Client, ClientError, ReqwestTransport},
    http::{
        SiteProfile,
        operation::{ActionName, Arguments, ArgumentsError, Operation, Requirement, SiteReaction},
    },
    model::{RawJson, ShapeError},
};
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Serialize)]
struct HarvestSourceList {
    only_active: bool,
}

#[derive(Deserialize)]
struct HarvestSource {
    title: Option<String>,
    url: String,
    #[serde(rename = "type")]
    kind: String,
}

impl Operation for HarvestSourceList {
    type Output = Vec<HarvestSource>;

    fn action(&self) -> ActionName {
        ActionName::from_static("harvest_source_list")
    }

    fn arguments(&self, _: &SiteProfile) -> Result<Arguments, ArgumentsError> {
        Arguments::try_new(self)
    }

    // A site without the plugin doesn't have the action, and says so.
    fn requirement(&self) -> Requirement {
        Requirement::plugin("harvest", SiteReaction::Refuses)
    }

    fn read(&self, result: RawJson) -> Result<Vec<HarvestSource>, ShapeError> {
        result.read()
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let address = env::args().nth(1).context("give the address of a portal")?;
    let client = Client::builder()
        .base_url(address.parse()?)
        .transport(ReqwestTransport::try_default()?)
        .build()?
        .detect()
        .await?;

    match client.send(&HarvestSourceList { only_active: true }).await {
        Ok(sources) => {
            for source in sources {
                println!("{} from {}, which is {}", source.title.unwrap_or_default(), source.url, source.kind);
            }
        }
        Err(ClientError::Unsupported(missing)) => println!("nothing was sent: {missing}"),
        Err(error) => return Err(error.into()),
    }
    Ok(())
}
