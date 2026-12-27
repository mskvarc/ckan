//! A user as you send it.

use crate::model::{ActivityEmails, DraftError, OtherFields, PluginExtras, State, SysadminRights, Unchecked, UserName};

drafts! {
    /// A user to create, or what an update writes over an existing one.
    ///
    /// The name and the e-mail address are required. The password isn't part of the draft: `user_create` and
    /// `user_update` take it separately.
    ///
    /// ```
    /// use ckan::model::UserDraft;
    ///
    /// let draft = UserDraft::builder()
    ///     .name("ada")
    ///     .email("ada@example.org")
    ///     .fullname("Ada Author")
    ///     .build()?;
    /// assert_eq!(
    ///     serde_json::to_string(&draft)?,
    ///     r#"{"name":"ada","email":"ada@example.org","fullname":"Ada Author"}"#
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    #[builder(finish_fn(name = finish, vis = ""))]
    UserDraft,
    /// What a patch changes in a user. Anything you don't set stays as it is.
    ///
    /// ```
    /// use ckan::model::{Change, UserChanges};
    ///
    /// let changes = UserChanges::builder()
    ///     .fullname("Ada Author")
    ///     .about(Change::Clear)
    ///     .build()?;
    /// assert_eq!(
    ///     serde_json::to_string(&changes)?,
    ///     r#"{"fullname":"Ada Author","about":""}"#
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// The struct is `#[non_exhaustive]` because later CKAN releases can add fields.
    #[builder(finish_fn(name = finish, vis = ""))]
    UserChanges,
    names {
        /// The name the user signs in with. No other user of the site may have it. From CKAN 2.11, a sysadmin can
        /// change the name of an existing user.
        name: UserName,
    }
    required {
        /// The e-mail address, which CKAN checks. No other user of the site may have it.
        email: String,
    }
    values {
        /// The full name.
        fullname: String,
        /// What the user says about themselves, in Markdown.
        about: String,
        /// The address of a picture. To send a file, give it to the call itself.
        image_url: String,
    }
    settings {
        /// Whether the user gets e-mails about what's new on the dashboard. By default they get none.
        activity_streams_email_notifications: ActivityEmails,
        /// The state, active by default. CKAN takes it only from a sysadmin and silently ignores it for anyone else.
        state: State,
        /// Whether the user is a sysadmin. CKAN takes it only from a sysadmin and silently ignores it for anyone else.
        sysadmin: SysadminRights,
        /// Data that plugins keep with the user, replacing everything that's there. CKAN takes it only from a sysadmin
        /// and silently ignores it for anyone else.
        #[builder(into)]
        plugin_extras: PluginExtras,
    }
    lists {}
}

impl<S: user_draft_builder::State> UserDraftBuilder<S> {
    /// Checks the name and builds the draft.
    ///
    /// # Errors
    ///
    /// Returns [`DraftError`] when CKAN would refuse the name.
    pub fn build(self) -> Result<UserDraft, DraftError>
    where
        S: user_draft_builder::IsComplete,
    {
        let draft = self.finish();
        DraftError::unless_none(draft.name.refused().into_iter())?;
        Ok(draft)
    }
}

impl<S: user_changes_builder::State> UserChangesBuilder<S> {
    /// Checks the name and builds the changes.
    ///
    /// # Errors
    ///
    /// Returns [`DraftError`] when CKAN would refuse the name.
    pub fn build(self) -> Result<UserChanges, DraftError>
    where
        S: user_changes_builder::IsComplete,
    {
        let changes = self.finish();
        DraftError::unless_none(changes.name.as_ref().and_then(Unchecked::refused).into_iter())?;
        Ok(changes)
    }
}

impl UserChanges {
    /// Whether the changes give the user another name.
    #[cfg(feature = "http")]
    pub(crate) const fn has_name(&self) -> bool {
        self.name.is_some()
    }
}
