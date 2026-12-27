//! `group_create`: a new group.

use crate::model::{Group, GroupDataset, GroupDraft, GroupType, List, MemberDraft, RecordId};

operation! {
    /// Creates a group and makes you an admin of it.
    ///
    /// Calls the `group_create` action, which is open to any user unless the site is configured differently.
    ///
    /// ```
    /// use ckan::{
    ///     http::{Upload, operation::GroupCreate},
    ///     model::{Capacity, GroupDraft},
    /// };
    ///
    /// let draft = GroupDraft::builder()
    ///     .name("water")
    ///     .title("Water")
    ///     .build()?;
    /// let create = GroupCreate::builder(&draft)
    ///     .users([("ada", Capacity::Editor)])
    ///     .image_upload(Upload::new("logo.png", vec![0x89, 0x50]))
    ///     .build();
    /// # let _ = create;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    GroupCreate<'a>, GroupCreateBuilder: "group_create" -> Group;
    start {
        /// The group.
        #[serde(flatten)]
        draft: &'a GroupDraft,
    }
    optional {
        /// The id. CKAN chooses one if you don't set it. From CKAN 2.11 on, only a sysadmin can set it, and it has to
        /// be a UUID. You can't combine it with a parent in the draft: CKAN answers with an `Internal` error and
        /// creates nothing. Give the group its parents in a patch instead.
        #[builder(into)]
        id: RecordId,
        /// The type, `group` by default. A site has other types when a plugin defines them, and a group keeps its type
        /// for good. CKAN fails with an `Internal` error for `organization`, which has its own action.
        #[builder(into)]
        #[serde(rename = "type")]
        group_type: GroupType,
        /// The users, each with a role. You're always an admin yourself, whatever you put here.
        #[builder(into)]
        users: List<MemberDraft>,
        /// The group's datasets.
        #[builder(into)]
        packages: List<GroupDataset>,
    }
    file {
        /// The image the site shows. Sites take PNG, GIF and JPEG files of at most 2 MB, unless configured differently.
        #[state(ImageUpload)]
        image_upload,
    }
}
