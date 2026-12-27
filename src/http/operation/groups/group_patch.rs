//! `group_patch`: changing individual fields of a group.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::{CkanVersion, Group, GroupChanges, GroupDataset, GroupRef, List, MemberDraft},
};

operation! {
    /// Changes individual fields of a group and keeps the rest.
    ///
    /// Calls the `group_patch` action, which is open to the group's admins.
    ///
    /// An empty list of `extras` removes the extra fields. That needs CKAN 2.12, because an older site silently keeps
    /// them all. On an older site, send a list with the fields you want to keep and the others are removed. To remove
    /// the last one too, set `deleted` in the [`other`](crate::model::Extra::other) of that extra.
    ///
    /// ```
    /// use ckan::{http::operation::GroupPatch, model::GroupChanges};
    ///
    /// let changes = GroupChanges::builder().title("Water").build()?;
    /// let patch = GroupPatch::builder("water", &changes).build();
    /// # let _ = patch;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    GroupPatch<'a>, GroupPatchBuilder: "group_patch" -> Group;
    start {
        /// The group.
        id: GroupRef,
        /// What to change.
        #[serde(flatten)]
        changes: &'a GroupChanges,
    }
    optional {
        /// The users the group has from now on, replacing the ones it has. An empty list removes them all, admins
        /// included. To add a single user, there's `group_member_create`.
        #[builder(into)]
        users: List<MemberDraft>,
        /// The datasets the group has from now on, replacing the ones it has. An empty list removes them all from the
        /// group.
        #[builder(into)]
        packages: List<GroupDataset>,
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
