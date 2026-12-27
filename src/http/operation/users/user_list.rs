//! `user_list`: the users.

use crate::model::{User, UserOrder};

operation! {
    /// Lists a site's users, except the deleted ones.
    ///
    /// Calls the `user_list` action, which is open to everyone unless the site hides its users from the public. It
    /// returns all of them: CKAN has no limit here.
    ///
    /// ```
    /// use ckan::{http::operation::UserList, model::UserOrder};
    ///
    /// let list = UserList::builder()
    ///     .q("ada")
    ///     .order_by(UserOrder::Created)
    ///     .build();
    /// # let _ = list;
    /// ```
    UserList, UserListBuilder: "user_list" -> Vec<User>;
    optional {
        /// Only users with this text in their name or full name, ignoring case. For a sysadmin it matches e-mail
        /// addresses too.
        #[builder(into)]
        q: String,
        /// Only the user with this e-mail address. This is for sysadmins, and CKAN refuses anyone else. CKAN 2.12
        /// ignores case here, but an older site needs the address exactly as it's written.
        #[builder(into)]
        email: String,
        /// The order, [`UserOrder::DisplayName`] by default.
        order_by: UserOrder,
        /// Also returns the user the site itself acts as.
        #[builder(with = || true)]
        include_site_user: bool,
    }
}
