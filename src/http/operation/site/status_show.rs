//! `status_show`: what a site says about itself.

use crate::model::SiteStatus;

operation! {
    /// Shows what a site says about itself: its title, its plugins and its version.
    ///
    /// Calls the `status_show` action, which is open to everyone. A site can hide its version, and then only a sysadmin
    /// sees it.
    ///
    /// ```
    /// use ckan::http::{ApiEndpoint, operation::StatusShow};
    ///
    /// let endpoint = ApiEndpoint::builder()
    ///     .base_url("https://data.example.org".parse()?)
    ///     .build()?;
    /// let request = endpoint.request(&StatusShow::builder().build())?;
    /// assert_eq!(request.method(), "POST");
    /// assert_eq!(
    ///     request.uri(),
    ///     "https://data.example.org/api/3/action/status_show"
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    StatusShow, StatusShowBuilder: "status_show" -> SiteStatus;
}
