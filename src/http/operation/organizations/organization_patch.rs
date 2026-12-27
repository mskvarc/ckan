//! `organization_patch`: changing individual fields of an organization.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::{CkanVersion, List, MemberDraft, Organization, OrganizationChanges, OrganizationRef},
};

operation! {
    /// Changes individual fields of an organization and keeps the rest.
    ///
    /// Calls the `organization_patch` action, which is open to the organization's admins.
    ///
    /// An empty list of `extras` removes the extra fields. That needs CKAN 2.12, because an older site silently keeps
    /// them all. On an older site, send a list with the fields you want to keep and the others are removed. To remove
    /// the last one too, set `deleted` in the [`other`](crate::model::Extra::other) of that extra.
    ///
    /// ```
    /// use ckan::{http::operation::OrganizationPatch, model::OrganizationChanges};
    ///
    /// let changes = OrganizationChanges::builder().title("Environment Agency").build()?;
    /// let patch = OrganizationPatch::builder("environment-agency", &changes).build();
    /// # let _ = patch;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    OrganizationPatch<'a>, OrganizationPatchBuilder: "organization_patch" -> Organization;
    start {
        /// The organization.
        id: OrganizationRef,
        /// What to change.
        #[serde(flatten)]
        changes: &'a OrganizationChanges,
    }
    optional {
        /// The users the organization has from now on, replacing the ones it has. An empty list removes them all,
        /// admins included. To add a single user, there's `organization_member_create`.
        #[builder(into)]
        users: List<MemberDraft>,
    }
    file {
        /// The image the site shows. Sites take PNG, GIF and JPEG files of at most 2 MB, unless configured differently.
        #[state(ImageUpload)]
        image_upload,
    }
    requirement |patch| Requirement::any().and(patch.changes.clears_extras().then(|| {
        Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads).of_argument("extras")
    }));
}
