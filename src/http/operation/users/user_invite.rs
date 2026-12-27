//! `user_invite`: inviting a user, who then chooses the password.

use crate::model::{AnyGroupRef, Capacity, User};

operation! {
    /// Creates a user with a role in a group or an organization, and e-mails them a link to choose a password.
    ///
    /// Calls the `user_invite` action, which is open to the group's admins. CKAN makes up the name from the e-mail
    /// address and a number. The user is [`State::Pending`](crate::model::State::Pending) until there's a password. If
    /// the site can't send the e-mail, it answers with a validation error and deletes the new user.
    ///
    /// ```
    /// use ckan::{http::operation::UserInvite, model::Capacity};
    ///
    /// let invite = UserInvite::builder("ada@example.org", "environment-agency")
    ///     .role(Capacity::Editor)
    ///     .build();
    /// # let _ = invite;
    /// ```
    UserInvite, UserInviteBuilder: "user_invite" -> User;
    start {
        /// The e-mail address, which no other user on the site may have.
        email: String,
        /// The group or the organization.
        group_id: AnyGroupRef,
    }
    required {
        /// The role: [`Capacity::Admin`], [`Capacity::Editor`] or [`Capacity::Member`]. CKAN refuses any role the site
        /// doesn't have.
        role: Capacity,
    }
}
