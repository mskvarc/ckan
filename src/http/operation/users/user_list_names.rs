//! `user_list`: the names of the users.

use crate::model::{UserName, UserOrder};

operation! {
    /// Lists the names of a site's users, except the deleted ones.
    ///
    /// Calls the `user_list` action without `all_fields`, which is open to everyone unless the site hides its users
    /// from the public. It's much faster than [`UserList`](crate::http::operation::UserList).
    ///
    /// ```
    /// use ckan::http::operation::UserListNames;
    ///
    /// let list = UserListNames::builder().q("ada").build();
    /// # let _ = list;
    /// ```
    UserListNames, UserListNamesBuilder: "user_list" -> Vec<UserName>;
    constant {
        /// Asks for the names only.
        all_fields: bool = false,
    }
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
