//! What a download is.

use crate::http::{SiteProfile, operation::Requirement};

/// A file on a site that isn't the answer to an action: where it is, and what it needs from the site.
///
/// The trait is open, so you can implement it for the files of any plugin:
///
/// ```
/// use ckan::http::{ApiEndpoint, download::Download};
///
/// /// A site's catalogue in RDF, from the `dcat` plugin.
/// struct Catalogue;
///
/// impl Download for Catalogue {
///     fn path(&self) -> Vec<&str> {
///         vec!["catalog.ttl"]
///     }
/// }
///
/// let endpoint = ApiEndpoint::builder()
///     .base_url("https://data.example.org/portal".parse()?)
///     .build()?;
/// let request = endpoint.download_request(&Catalogue)?;
/// assert_eq!(request.uri().path(), "/portal/catalog.ttl");
/// # Ok::<(), anyhow::Error>(())
/// ```
///
/// Any method added to the trait later will have a default, so your implementation keeps compiling.
pub trait Download {
    /// The parts of the file's path, below the site's address. Anything that isn't allowed in a path is escaped when
    /// the request is made, including a `/`.
    fn path(&self) -> Vec<&str>;

    /// The arguments that go after the path, each a name and a value, the way `site` takes them. Anything that isn't
    /// allowed in an address is escaped when the request is made. By default there are none.
    fn query(&self, _site: &SiteProfile) -> Vec<(&'static str, String)> {
        Vec::new()
    }

    /// What the download needs from the site. By default it needs nothing.
    fn requirement(&self) -> Requirement {
        Requirement::any()
    }
}
