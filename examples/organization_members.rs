//! Creates an organization and gives a user a role in it, using a sysadmin's token, then purges it again.
//!
//! `CKAN_API_TOKEN=... cargo run --example organization_members -- https://data.example.org ada`

use anyhow::Context;
use ckan::{
    client::{Client, ReqwestTransport},
    http::ActionErrorKind,
    model::{Capacity, Organization, OrganizationChanges, OrganizationDraft, Permission},
};
use std::env;

const NAME: &str = "example-environment-agency";

fn print_members(organization: &Organization) {
    for user in organization.users.iter().flatten() {
        println!("  {} has the role {:?}", user.display_name, user.capacity);
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut arguments = env::args().skip(1);
    let address = arguments.next().context("give the address of a portal")?;
    let user = arguments.next().context("give the name of a user")?;
    let client = Client::builder()
        .base_url(address.parse()?)
        .token(env::var("CKAN_API_TOKEN").context("set CKAN_API_TOKEN")?.parse()?)
        .transport(ReqwestTransport::try_default()?)
        .build()?;
    let organizations = client.organizations();

    // An earlier run may have left the organization behind.
    match organizations.purge(NAME).send().await {
        Ok(()) => println!("purged what an earlier run left"),
        Err(error) if error.kind() == Some(&ActionErrorKind::NotFound) => {}
        Err(error) => return Err(error.into()),
    }
    let draft = OrganizationDraft::builder()
        .name(NAME)
        .title("Environment Agency")
        .extras([("region", "north")])
        .build()?;
    let created = organizations.create(&draft).send().await?;
    println!("created {}", created.name);

    organizations.member_create(NAME, &user).role(Capacity::Editor).send().await?;
    print_members(&organizations.show(NAME).include_users().send().await?);
    let theirs = organizations.list_for_user().id(&user).permission(Permission::CreateDataset).send().await?;
    println!("{user} can publish for {} organizations", theirs.len());

    // A second role replaces the first.
    organizations.member_create(NAME, &user).role(Capacity::Member).send().await?;
    let changes = OrganizationChanges::builder().description("Air, water and soil.").build()?;
    organizations.patch(NAME, &changes).send().await?;
    print_members(&organizations.show(NAME).include_users().send().await?);

    organizations.member_delete(NAME, &user).send().await?;
    organizations.purge(NAME).send().await?;
    println!("purged {NAME}");
    Ok(())
}
