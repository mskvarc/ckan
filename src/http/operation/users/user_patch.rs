//! `user_patch`: changing individual fields of a user.

use crate::{
    http::operation::{Requirement, SiteReaction},
    model::{CkanVersion, NewPassword, User, UserChanges, UserRef},
};

operation! {
    /// Changes individual fields of a user and keeps the rest.
    ///
    /// Calls the `user_patch` action, which is open to that user and to sysadmins. If the user has no e-mail address,
    /// CKAN refuses the call unless the patch has one.
    ///
    /// ```
    /// use ckan::{http::operation::UserPatch, model::UserChanges};
    ///
    /// let changes = UserChanges::builder().fullname("Ada Author").build()?;
    /// let patch = UserPatch::builder("ada", &changes)
    ///     .password("correct horse battery")
    ///     .build();
    /// assert!(!format!("{patch:?}").contains("horse"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    UserPatch<'a>, UserPatchBuilder: "user_patch" -> User;
    start {
        /// The user.
        id: UserRef,
        /// What to change. A new `name` needs CKAN 2.11 and a sysadmin: an older site refuses it.
        #[serde(flatten)]
        changes: &'a UserChanges,
    }
    optional {
        /// The new password, or the [`PasswordHash`](crate::model::PasswordHash) of one.
        #[builder(into)]
        #[serde(flatten)]
        password: NewPassword,
    }
    file {
        /// The picture. Sites take PNG, GIF and JPEG files of at most 2 MB, unless configured differently.
        #[state(ImageUpload)]
        image_upload,
    }
    requirement |patch| Requirement::any().and(patch.changes.has_name().then(|| {
        Requirement::since(CkanVersion::new(2, 11, 0), SiteReaction::Refuses).of_argument("name")
    }));
}
