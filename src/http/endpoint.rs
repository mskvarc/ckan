//! The site an operation is sent to, and how the client talks to it.

use crate::{http::SiteProfile, model::SecretToken};
use bon::bon;
use http::{
    HeaderMap,
    HeaderName,
    HeaderValue,
    header::{ACCEPT, AUTHORIZATION, CONNECTION, CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE, HOST, TRANSFER_ENCODING},
};
use url::Url;

/// The site an operation is sent to, and how the client talks to it.
///
/// It holds the site's address, your token, what's known about the site, and any extra headers.
///
/// ```
/// use ckan::http::ApiEndpoint;
///
/// let endpoint = ApiEndpoint::builder()
///     .base_url("https://data.example.org/portal".parse()?)
///     .token("eyJhbGciOiJIUzI1NiJ9.e30.x".parse()?)
///     .build()?;
/// assert_eq!(
///     endpoint.base_url().as_str(),
///     "https://data.example.org/portal/"
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiEndpoint {
    /// The site's address, always ending in `/`.
    base_url: Url,
    /// Your token, or `None` for an anonymous client.
    token: Option<SecretToken>,
    /// The header that carries the token.
    token_header: HeaderName,
    /// What's known about the site.
    profile: SiteProfile,
    /// Extra headers for every request.
    headers: HeaderMap,
}

/// Why an address, or a setting for every request, is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ApiEndpointError {
    /// The address isn't that of a web site.
    #[error("the address of a site starts with http:// or https://")]
    NotHttp,
    /// The address has a query or a fragment, so the path of an action can't follow it.
    #[error("the address of a site has no query and no fragment")]
    QueryOrFragment,
    /// The address has a user name or a password in it. These would be sent in the header CKAN reads the token from,
    /// and shown wherever the address is.
    #[error("the address of a site has no user name and no password")]
    Credentials,
    /// The client sets this header itself.
    #[error("the header {name} is set by the client")]
    ReservedHeader {
        /// The header.
        name: HeaderName,
    },
}

#[bon]
impl ApiEndpoint {
    /// Checks and stores how to reach a site.
    ///
    /// `base_url` is the site's address, such as `https://demo.ckan.org/`, including the path it's mounted at if there
    /// is one. The path of the API isn't part of it. `token_header` is the header that carries the token,
    /// `Authorization` unless the site is configured with another one.
    ///
    /// # Errors
    ///
    /// Returns [`ApiEndpointError`] when the address isn't that of a web site, when it has a query, a fragment or
    /// credentials, or when the token would go in a header the client sets itself.
    #[builder]
    pub fn new(
        mut base_url: Url,
        token: Option<SecretToken>,
        #[builder(default = AUTHORIZATION)] token_header: HeaderName,
        #[builder(default)] profile: SiteProfile,
    ) -> Result<ApiEndpoint, ApiEndpointError> {
        if !matches!(base_url.scheme(), "http" | "https") {
            return Err(ApiEndpointError::NotHttp);
        }
        if base_url.query().is_some() || base_url.fragment().is_some() {
            return Err(ApiEndpointError::QueryOrFragment);
        }
        if !base_url.username().is_empty() || base_url.password().is_some() {
            return Err(ApiEndpointError::Credentials);
        }
        if is_reserved(&token_header) {
            return Err(ApiEndpointError::ReservedHeader { name: token_header });
        }
        if !base_url.path().ends_with('/') {
            let path = format!("{}/", base_url.path());
            base_url.set_path(&path);
        }
        let base_url = base_url;
        Ok(ApiEndpoint {
            base_url,
            token,
            token_header,
            profile,
            headers: HeaderMap::new(),
        })
    }
}

impl ApiEndpoint {
    /// The site's address, ending in `/`.
    #[must_use]
    pub const fn base_url(&self) -> &Url {
        &self.base_url
    }

    /// Your token, or `None` for an anonymous client.
    #[must_use]
    pub const fn token(&self) -> Option<&SecretToken> {
        self.token.as_ref()
    }

    /// The header that carries the token.
    #[must_use]
    pub const fn token_header(&self) -> &HeaderName {
        &self.token_header
    }

    /// What's known about the site.
    #[must_use]
    pub const fn profile(&self) -> &SiteProfile {
        &self.profile
    }

    /// The extra headers for every request.
    #[must_use]
    pub const fn headers(&self) -> &HeaderMap {
        &self.headers
    }

    /// Returns the same endpoint, but calling with `token`.
    #[must_use]
    pub fn with_token(mut self, token: SecretToken) -> ApiEndpoint {
        self.token = Some(token);
        self
    }

    /// Returns the same endpoint, but calling anonymously.
    #[must_use]
    pub fn without_token(mut self) -> ApiEndpoint {
        self.token = None;
        self
    }

    /// Returns the same endpoint, with `profile` as what's known about the site.
    #[must_use]
    pub fn with_profile(mut self, profile: SiteProfile) -> ApiEndpoint {
        self.profile = profile;
        self
    }

    /// Returns the same endpoint, but sending the header `name: value` with every request, instead of any earlier value
    /// of that header. `Debug` doesn't show the value, because it can be a key to a gateway.
    ///
    /// ```
    /// use ckan::http::ApiEndpoint;
    /// use http::{HeaderValue, header::USER_AGENT};
    ///
    /// let endpoint = ApiEndpoint::builder()
    ///     .base_url("https://data.example.org".parse()?)
    ///     .build()?
    ///     .with_header(USER_AGENT, HeaderValue::from_static("catalogue-sync/1.0"))?;
    /// assert_eq!(endpoint.headers()[USER_AGENT], "catalogue-sync/1.0");
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ApiEndpointError::ReservedHeader`] for a header the client sets itself, including the one that carries
    /// the token.
    pub fn with_header(mut self, name: HeaderName, mut value: HeaderValue) -> Result<ApiEndpoint, ApiEndpointError> {
        if is_reserved(&name) || name == self.token_header {
            return Err(ApiEndpointError::ReservedHeader { name });
        }
        value.set_sensitive(true);
        self.headers.insert(name, value);
        Ok(self)
    }
}

/// Whether the client or its transport sets this header itself.
fn is_reserved(name: &HeaderName) -> bool {
    [ACCEPT, CONNECTION, CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE, HOST, TRANSFER_ENCODING].contains(name)
}

#[cfg(test)]
mod tests {
    use crate::http::{ApiEndpoint, ApiEndpointError, operation::StatusShow};
    use http::{
        HeaderName,
        HeaderValue,
        header::{AUTHORIZATION, CONTENT_TYPE, HOST},
    };
    use url::Url;

    fn endpoint(base_url: &str) -> Result<ApiEndpoint, ApiEndpointError> {
        ApiEndpoint::builder().base_url(Url::parse(base_url).unwrap()).build()
    }

    #[test]
    fn an_address_that_no_action_can_follow_is_refused() {
        assert_eq!(endpoint("ftp://data.example.org"), Err(ApiEndpointError::NotHttp));
        assert_eq!(endpoint("mailto:data@example.org"), Err(ApiEndpointError::NotHttp));
        assert_eq!(endpoint("https://data.example.org/?lang=en"), Err(ApiEndpointError::QueryOrFragment));
        assert_eq!(endpoint("https://data.example.org/#top"), Err(ApiEndpointError::QueryOrFragment));
        assert_eq!(endpoint("https://staging:open@data.example.org/"), Err(ApiEndpointError::Credentials));
        assert_eq!(endpoint("https://staging@data.example.org/"), Err(ApiEndpointError::Credentials));
    }

    #[test]
    fn an_address_with_and_without_a_slash_at_its_end_is_the_same() {
        assert_eq!(endpoint("https://data.example.org/portal"), endpoint("https://data.example.org/portal/"));
    }

    #[test]
    fn neither_an_endpoint_nor_its_requests_show_the_value_of_a_header() {
        let (gateway, key) = (HeaderName::from_static("x-gateway-key"), HeaderValue::from_static("hunter2"));
        let endpoint = endpoint("https://data.example.org").unwrap().with_header(gateway.clone(), key).unwrap();
        let request = endpoint.request(&StatusShow::builder().build()).unwrap();
        for shown in [format!("{endpoint:?}"), format!("{request:?}")] {
            assert!(shown.contains(gateway.as_str()) && !shown.contains("hunter2"), "{shown}");
        }
        assert_eq!(request.headers()[gateway], "hunter2");
    }

    #[test]
    fn a_header_the_client_sets_itself_is_refused() {
        let reserved = |name: HeaderName| Err(ApiEndpointError::ReservedHeader { name });
        let base_url = Url::parse("https://data.example.org").unwrap();
        let in_header = |name: HeaderName| ApiEndpoint::builder().base_url(base_url.clone()).token_header(name).build();
        assert_eq!(in_header(CONTENT_TYPE), reserved(CONTENT_TYPE));

        let with = |endpoint: ApiEndpoint, name: HeaderName| endpoint.with_header(name, HeaderValue::from_static("x"));
        assert_eq!(with(in_header(AUTHORIZATION).unwrap(), HOST), reserved(HOST));
        assert_eq!(with(in_header(AUTHORIZATION).unwrap(), AUTHORIZATION), reserved(AUTHORIZATION));

        let custom = HeaderName::from_static("x-ckan-api-key");
        assert_eq!(with(in_header(custom.clone()).unwrap(), custom.clone()), reserved(custom.clone()));
        assert!(with(in_header(custom).unwrap(), AUTHORIZATION).is_ok());
    }
}
