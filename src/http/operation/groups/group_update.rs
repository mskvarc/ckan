//! `group_update`: overwriting a group.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::{CkanVersion, Group, GroupDataset, GroupDraft, GroupRef, List, Members},
};

operation! {
    /// Overwrites an existing group.
    ///
    /// Calls the `group_update` action, which is open to the group's admins. To change individual fields and keep the
    /// rest, on every release, there's `group_patch`.
    ///
    /// An update doesn't treat everything the draft leaves out the same way:
    ///
    /// - The title, the description, the image, the approval and the state stay as they are. To remove one of the
    ///   texts, put [`Change::Clear`](crate::model::Change::Clear) in the draft.
    /// - The group loses its parents.
    /// - From CKAN 2.12 on, the extra fields are removed. An older site silently **keeps all of them** when the draft
    ///   has none.
    ///
    /// You have to say what happens to the users, because releases differ in what they do when you don't: CKAN 2.12
    /// keeps them, but an older site removes all of them, admins included. That's why [`Members::Keep`] is only sent to
    /// a site that's known to run CKAN 2.12 or later. For any other site, send back the users the group has:
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::{
    ///     client::{Client, Transport},
    ///     model::GroupDraft,
    /// };
    ///
    /// async fn rewrite<T: Transport>(client: &Client<T>, draft: &GroupDraft) -> Result<()> {
    ///     let groups = client.groups();
    ///     let current = groups.show("water").include_users().send().await?;
    ///     let users = current.users.into_iter().flatten();
    ///     groups
    ///         .update("water", draft)
    ///         .users(users.filter_map(|user| Some((user.name, user.capacity?))))
    ///         .send()
    ///         .await?;
    ///     Ok(())
    /// }
    /// ```
    GroupUpdate<'a>, GroupUpdateBuilder: "group_update" -> Group;
    start {
        /// The group to overwrite.
        id: GroupRef,
        /// What to write over it.
        #[serde(flatten)]
        draft: &'a GroupDraft,
    }
    required {
        /// What happens to the users: [`Members::Keep`], or the users the group has from now on.
        #[builder(into)]
        #[serde(skip_serializing_if = "Members::is_keep")]
        users: Members,
    }
    optional {
        /// The datasets the group has from now on. If you don't set this, they stay as they are, on every release.
        #[builder(into)]
        packages: List<GroupDataset>,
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
