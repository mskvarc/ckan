//! `user_update`: overwriting a user.

use crate::model::{NewPassword, User, UserDraft, UserRef};

operation! {
    /// Overwrites an existing user.
    ///
    /// Calls the `user_update` action, which is open to that user and to sysadmins. CKAN keeps everything the draft
    /// doesn't set, on every release, so the only difference from `user_patch` is that this call has to have the e-mail
    /// address.
    ///
    /// CKAN 2.10 refuses to change a user's name, and later releases only take a new one from a sysadmin.
    ///
    /// ```
    /// use ckan::{http::operation::UserUpdate, model::UserDraft};
    ///
    /// let draft = UserDraft::builder()
    ///     .name("ada")
    ///     .email("ada@example.org")
    ///     .fullname("Ada Author")
    ///     .build()?;
    /// let update = UserUpdate::builder("ada", &draft).build();
    /// # let _ = update;
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    UserUpdate<'a>, UserUpdateBuilder: "user_update" -> User;
    start {
        /// The user to overwrite.
        id: UserRef,
        /// What to write over the user.
        #[serde(flatten)]
        draft: &'a UserDraft,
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
}
