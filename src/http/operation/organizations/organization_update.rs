//! `organization_update`: overwriting an organization.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::{CkanVersion, Members, Organization, OrganizationDraft, OrganizationRef},
};

operation! {
    /// Overwrites an existing organization.
    ///
    /// Calls the `organization_update` action, which is open to the organization's admins. To change individual fields
    /// and keep the rest, on every release, there's `organization_patch`.
    ///
    /// An update doesn't treat everything the draft leaves out the same way:
    ///
    /// - The title, the description, the image, the approval and the state stay as they are. To remove one of the
    ///   texts, put [`Change::Clear`](crate::model::Change::Clear) in the draft.
    /// - The organization loses its parents.
    /// - From CKAN 2.12 on, the extra fields are removed. An older site silently **keeps all of them** when the draft
    ///   has none.
    ///
    /// You have to say what happens to the users, because releases differ in what they do when you don't: CKAN 2.12
    /// keeps them, but an older site removes all of them, admins included. That's why [`Members::Keep`] is only sent to
    /// a site that's known to run CKAN 2.12 or later. For any other site, send back the users the organization has:
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::{
    ///     client::{Client, Transport},
    ///     model::OrganizationDraft,
    /// };
    ///
    /// async fn rewrite<T: Transport>(client: &Client<T>, draft: &OrganizationDraft) -> Result<()> {
    ///     let organizations = client.organizations();
    ///     let current = organizations.show("environment-agency").include_users().send().await?;
    ///     let users = current.users.into_iter().flatten();
    ///     organizations
    ///         .update("environment-agency", draft)
    ///         .users(users.filter_map(|user| Some((user.name, user.capacity?))))
    ///         .send()
    ///         .await?;
    ///     Ok(())
    /// }
    /// ```
    OrganizationUpdate<'a>, OrganizationUpdateBuilder: "organization_update" -> Organization;
    start {
        /// The organization to overwrite.
        id: OrganizationRef,
        /// What to write over it.
        #[serde(flatten)]
        draft: &'a OrganizationDraft,
    }
    required {
        /// What happens to the users: [`Members::Keep`], or the users the organization has from now on.
        #[builder(into)]
        #[serde(skip_serializing_if = "Members::is_keep")]
        users: Members,
    }
    file {
        /// The image the site shows. Sites take PNG, GIF and JPEG files of at most 2 MB, unless configured differently.
        #[state(ImageUpload)]
        image_upload,
    }
    requirement |update| Requirement::any().and(update.users.is_keep().then(|| {
        Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads).of_argument("users")
    }));
}
