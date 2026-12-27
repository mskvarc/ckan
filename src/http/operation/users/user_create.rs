//! `user_create`: a new user.

use crate::model::{NewPassword, RecordId, User, UserDraft};

operation! {
    /// Creates a user.
    ///
    /// Calls the `user_create` action, which only a sysadmin may use unless the site is configured differently. With
    /// `user_invite`, users choose the password themselves.
    ///
    /// ```
    /// use ckan::{http::operation::UserCreate, model::UserDraft};
    ///
    /// let draft = UserDraft::builder()
    ///     .name("ada")
    ///     .email("ada@example.org")
    ///     .build()?;
    /// let create = UserCreate::builder(&draft, "correct horse battery").build();
    /// assert!(!format!("{create:?}").contains("horse"));
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    UserCreate<'a>, UserCreateBuilder: "user_create" -> User;
    start {
        /// The user.
        #[serde(flatten)]
        draft: &'a UserDraft,
        /// The password, or the [`PasswordHash`](crate::model::PasswordHash) of one.
        #[serde(flatten)]
        password: NewPassword,
    }
    optional {
        /// The id. CKAN chooses one if you don't set it. Only a sysadmin can set it, and from CKAN 2.11 on it has to be
        /// a UUID.
        #[builder(into)]
        id: RecordId,
        /// Also creates an API token. You'll find it in the answer's [`token`](crate::model::User::token), and it isn't
        /// shown again. Needs CKAN 2.11: an older site silently ignores this.
        #[since(2, 11, Misreads)]
        #[builder(with = || true)]
        with_apitoken: bool,
    }
    file {
        /// The picture. Sites take PNG, GIF and JPEG files of at most 2 MB, unless configured differently.
        #[state(ImageUpload)]
        image_upload,
    }
}
