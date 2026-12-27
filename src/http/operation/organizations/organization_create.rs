//! `organization_create`: a new organization.

use crate::model::{GroupType, List, MemberDraft, Organization, OrganizationDraft, RecordId};

operation! {
    /// Creates an organization and makes you an admin of it.
    ///
    /// Calls the `organization_create` action, which is open to any user unless the site is configured differently.
    ///
    /// ```
    /// use ckan::{
    ///     http::{Upload, operation::OrganizationCreate},
    ///     model::{Capacity, OrganizationDraft},
    /// };
    ///
    /// let draft = OrganizationDraft::builder()
    ///     .name("environment-agency")
    ///     .title("Environment Agency")
    ///     .build()?;
    /// let create = OrganizationCreate::builder(&draft)
    ///     .users([("ada", Capacity::Editor)])
    ///     .image_upload(Upload::new("logo.png", vec![0x89, 0x50]))
    ///     .build();
    /// # let _ = create;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    OrganizationCreate<'a>, OrganizationCreateBuilder: "organization_create" -> Organization;
    start {
        /// The organization.
        #[serde(flatten)]
        draft: &'a OrganizationDraft,
    }
    optional {
        /// The id. CKAN chooses one if you don't set it. From CKAN 2.11 on, only a sysadmin can set it, and it has to
        /// be a UUID. You can't combine it with a parent in the draft: CKAN answers with an `Internal` error and
        /// creates nothing. Give the organization its parents in a patch instead.
        #[builder(into)]
        id: RecordId,
        /// The type, `organization` by default. A site has other types when a plugin defines them, and an organization
        /// keeps its type for good.
        #[builder(into)]
        #[serde(rename = "type")]
        organization_type: GroupType,
        /// The users, each with a role. You're always an admin yourself, whatever you put here.
        #[builder(into)]
        users: List<MemberDraft>,
    }
    file {
        /// The image the site shows. Sites take PNG, GIF and JPEG files of at most 2 MB, unless configured differently.
        #[state(ImageUpload)]
        image_upload,
    }
}
