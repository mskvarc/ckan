//! Changes only some fields of a dataset, using a sysadmin's token: with a patch, with a change that has a condition,
//! and with an update that says what happens to the resources.
//!
//! `CKAN_API_TOKEN=... cargo run --example change_dataset -- https://data.example.org environment-agency`

use anyhow::Context;
use ckan::{
    client::{Client, ReqwestTransport},
    http::ActionErrorKind,
    model::{Change, DatasetChanges, DatasetDraft, FieldPath, ResourceDraft, Resources},
};
use std::env;

const NAME: &str = "example-river-levels";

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

    // An earlier run may have left the dataset behind.
    match datasets.purge(NAME).send().await {
        Ok(()) => println!("purged what an earlier run left"),
        Err(error) if error.kind() == Some(&ActionErrorKind::NotFound) => {}
        Err(error) => return Err(error.into()),
    }
    let draft = DatasetDraft::builder()
        .name(NAME)
        .title("River levels")
        .notes("Daily means.")
        .version("1.0")
        .owner_org(organization)
        .build()?;
    let levels = ResourceDraft::builder().name("Levels").url("https://example.org/levels.csv").build();
    datasets.create(&draft).resources([levels]).send().await?;

    // A patch keeps whatever you don't name.
    let changes = DatasetChanges::builder().title("River levels since 1990").notes(Change::Clear).build()?;
    let patched = datasets.patch(NAME, &changes).send().await?;
    println!("patched: {:?}, notes {:?}, version {:?}", patched.title, patched.notes, patched.version);

    // A revision reaches into the resources, and CKAN only makes it while the dataset is still as we last saw it.
    let first = FieldPath::from("resources").nth(0);
    let revise = || {
        datasets
            .revise(&patched.id)
            .matching("metadata_modified", patched.metadata_modified)
            .update(first.clone().field("description"), "One line for each day")
    };
    revise().send().await?;
    match revise().send().await {
        Err(error) if matches!(error.kind(), Some(ActionErrorKind::Validation(_))) => {
            println!("not revised again, because the dataset has changed in the meantime");
        }
        other => println!("revised twice: {}", other.is_ok()),
    }

    // An update replaces the dataset. Before 2.12, CKAN removes any resources the call doesn't mention, so the call
    // says what happens to them, and the client doesn't send `Resources::Keep` to an older site.
    let kept = match datasets.update(NAME, &draft).resources(Resources::Keep).send().await {
        Ok(updated) => updated,
        Err(error) => {
            println!("not kept: {:#}", anyhow::Error::from(error));
            let current = datasets.show(NAME).send().await?;
            datasets.update(NAME, &draft).resources(current.resources).send().await?
        }
    };
    println!("updated: {:?} with {} resource", kept.title, kept.resources.len());

    datasets.purge(NAME).send().await?;
    println!("purged {NAME}");
    Ok(())
}
