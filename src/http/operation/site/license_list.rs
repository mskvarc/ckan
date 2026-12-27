//! `license_list`: a site's licences.

use crate::model::License;

operation! {
    /// Lists the licences a site's datasets can have.
    ///
    /// Calls the `license_list` action, which is open to everyone. A site can have its own list instead of the one CKAN
    /// comes with.
    ///
    /// ```
    /// use ckan::http::operation::LicenseList;
    ///
    /// let list = LicenseList::builder().build();
    /// # let _ = list;
    /// ```
    LicenseList, LicenseListBuilder: "license_list" -> Vec<License>;
}
