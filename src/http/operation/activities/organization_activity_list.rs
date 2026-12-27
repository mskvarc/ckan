//! `organization_activity_list`: what happened to an organization.

use crate::model::{Activity, ActivityType, List, OrganizationRef};

activity_list! {
    /// Lists what happened to an organization and its public datasets, latest first.
    ///
    /// Calls the `organization_activity_list` action. You need to be allowed to see the organization's activities. From
    /// a client's handle, the builder also has `pages()`, which returns all of them.
    ///
    /// ```
    /// use ckan::http::operation::OrganizationActivityList;
    ///
    /// let list = OrganizationActivityList::builder("environment-agency").limit(10).build();
    /// # let _ = list;
    /// ```
    OrganizationActivityList, OrganizationActivityListBuilder: "organization_activity_list";
    start {
        /// The organization.
        id: OrganizationRef,
    }
    optional {
        /// Only activities of these types. An empty list means no condition.
        #[builder(into)]
        activity_types: List<ActivityType>,
        /// Also returns activities of users the site hides, such as its own programs. This is for sysadmins, and CKAN
        /// ignores it for anyone else.
        #[builder(with = || true)]
        include_hidden_activity: bool,
    }
}
