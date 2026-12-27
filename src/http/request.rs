//! The one request pipeline, where every operation becomes an HTTP request.

use crate::http::{
    ApiEndpoint,
    FileStream,
    RequestBody,
    Unsupported,
    download::Download,
    form::Form,
    operation::{ActionName, ArgumentName, Arguments, ArgumentsError, Operation},
};
use bytes::Bytes;
use http::{
    HeaderName,
    HeaderValue,
    Method,
    Request,
    Uri,
    header::{ACCEPT, CONTENT_TYPE, InvalidHeaderValue},
    uri::InvalidUri,
};
use mediatype::{MediaType, names};

/// The media type of every answer from the Action API, and of every request without a file.
const JSON: MediaType<'static> = MediaType::new(names::APPLICATION, names::JSON);
/// The media type for a file that can be of any type.
const ANYTHING: MediaType<'static> = MediaType::new(names::_STAR, names::_STAR);

/// Why an operation isn't turned into a request.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RequestError {
    /// The site lacks something the call needs, or may lack it and would then misread the call.
    #[error("the site does not support the call")]
    Unsupported(#[from] Unsupported),
    /// The arguments can't be sent.
    #[error("the arguments of the call cannot be sent")]
    Arguments(#[from] ArgumentsError),
    /// The action's name can't be used in an address.
    #[error("`{name}` cannot be the name of an action: it has only letters, digits, `_` and `-`")]
    ActionName {
        /// The name.
        name: ActionName,
    },
    /// A part of a file's path is `.` or `..`, which in an address means the place it's in, or the one above.
    #[error("`{part}` cannot be a part of the path of a file")]
    PathPart {
        /// The part.
        part: String,
    },
    /// The address of the action or of the file isn't valid.
    #[error("the address of the action is not valid")]
    Uri(#[from] InvalidUri),
    /// A header can't carry its value.
    #[error("the header {name} cannot carry its value")]
    Header {
        /// The header.
        name: HeaderName,
        /// Why.
        #[source]
        source: InvalidHeaderValue,
    },
}

impl ApiEndpoint {
    /// Turns an operation into the HTTP request that calls its action on this site. It's a `POST` with the arguments as
    /// JSON, or as a form when one of them is a file.
    ///
    /// `Debug` of the request doesn't show the token, but it does show the body, and with it the password if the
    /// operation has one.
    ///
    /// ```
    /// use ckan::http::{ApiEndpoint, operation::StatusShow};
    ///
    /// let endpoint = ApiEndpoint::builder()
    ///     .base_url("https://data.example.org".parse()?)
    ///     .token("eyJhbGciOiJIUzI1NiJ9.e30.x".parse()?)
    ///     .build()?;
    /// let request = endpoint.request(&StatusShow::builder().build())?;
    /// assert_eq!(request.body(), "{}");
    /// assert_eq!(
    ///     request.headers()["authorization"],
    ///     "eyJhbGciOiJIUzI1NiJ9.e30.x"
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`RequestError::Unsupported`] when the site lacks something the call needs, or may lack it and would
    /// then misread the call. Returns another [`RequestError`] when the operation can't be written as a request.
    pub fn request<O: Operation + ?Sized>(&self, operation: &O) -> Result<Request<Bytes>, RequestError> {
        let arguments = self.arguments(operation)?;
        arguments.check_files(None)?;
        let (media_type, body) = if arguments.files().is_empty() {
            (JSON.to_string(), arguments.json().into())
        } else {
            let form = form_of(&arguments);
            let media_type = form.media_type();
            let (form, end) = form.finish();
            (media_type, [form, end].concat().into())
        };
        self.call(operation, &media_type, body)
    }

    /// Turns an operation into the HTTP request that calls its action on this site and uploads `file` piece by piece,
    /// as the argument `argument`.
    ///
    /// # Errors
    ///
    /// Returns [`RequestError`] when [`request`](Self::request) would, and also when the operation already has a value
    /// or a file for `argument`.
    pub fn streaming_request<O: Operation + ?Sized>(
        &self,
        operation: &O,
        argument: &ArgumentName,
        file: FileStream,
    ) -> Result<Request<RequestBody>, RequestError> {
        let arguments = self.arguments(operation)?;
        arguments.check_files(Some(argument))?;
        let mut form = form_of(&arguments);
        form.start_file(argument, &file.file_name, &file.media_type);
        let media_type = form.media_type();
        let (before, after) = form.finish();
        self.call(operation, &media_type, RequestBody::around(before, file.pieces, file.size, after))
    }

    /// Turns a download into the HTTP request for its file, which is a `GET`.
    ///
    /// ```
    /// use ckan::http::{ApiEndpoint, download::ResourceDownload};
    ///
    /// let endpoint = ApiEndpoint::builder()
    ///     .base_url("https://data.example.org".parse()?)
    ///     .build()?;
    /// let request = endpoint.download_request(&ResourceDownload::new("air-quality-2025", "a1b2"))?;
    /// assert_eq!(
    ///     request.uri().path(),
    ///     "/dataset/air-quality-2025/resource/a1b2/download"
    /// );
    /// # Ok::<(), anyhow::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`RequestError::Unsupported`] when the site lacks something the download needs, or may lack it and would
    /// then misread the request. Returns another [`RequestError`] when the download can't be written as a request.
    pub fn download_request<D: Download + ?Sized>(&self, download: &D) -> Result<Request<Bytes>, RequestError> {
        self.profile().check(&download.requirement())?;
        let path = download.path();
        if let Some(part) = path.iter().find(|part| matches!(**part, "." | "..")) {
            return Err(RequestError::PathPart { part: (*part).to_owned() });
        }
        // Cloned because the file's address is built from the site's address, which the endpoint keeps.
        let mut address = self.base_url().clone();
        if let Ok(mut segments) = address.path_segments_mut() {
            segments.pop_if_empty().extend(path);
        }
        let query = download.query(self.profile());
        if !query.is_empty() {
            address.query_pairs_mut().extend_pairs(query);
        }
        let address = address;
        self.addressed(Method::GET, Uri::try_from(address.as_str())?, &ANYTHING.to_string(), Bytes::new())
    }

    /// The arguments of an operation, if the site supports it.
    fn arguments<O: Operation + ?Sized>(&self, operation: &O) -> Result<Arguments, RequestError> {
        self.profile().check(&operation.requirement())?;
        Ok(operation.arguments(self.profile())?)
    }

    /// The call to an action, with its arguments in `body`.
    fn call<O: Operation + ?Sized, B>(&self, operation: &O, media_type: &str, body: B) -> Result<Request<B>, RequestError> {
        let name = operation.action();
        if !name.is_addressable() {
            return Err(RequestError::ActionName { name });
        }
        let address = Uri::try_from(format!("{}api/3/action/{name}", self.base_url()))?;
        let mut request = self.addressed(Method::POST, address, &JSON.to_string(), body)?;
        request.headers_mut().insert(CONTENT_TYPE, header_value(&CONTENT_TYPE, media_type)?);
        Ok(request)
    }

    /// A request from the caller to this site, for an answer of the media type `accept`.
    fn addressed<B>(&self, method: Method, address: Uri, accept: &str, body: B) -> Result<Request<B>, RequestError> {
        let mut request = Request::new(body);
        *request.method_mut() = method;
        *request.uri_mut() = address;
        let headers = request.headers_mut();
        // Cloned because the request owns its headers, and the endpoint keeps its own for the next one.
        headers.extend(self.headers().clone());
        headers.insert(ACCEPT, header_value(&ACCEPT, accept)?);
        if let Some(token) = self.token() {
            let mut value = header_value(self.token_header(), token.expose())?;
            // Keeps the token out of the request's `Debug` output and out of the HTTP/2 header table.
            value.set_sensitive(true);
            headers.insert(self.token_header(), value);
        }
        Ok(request)
    }
}

/// The form with `arguments`, including the files among them.
fn form_of(arguments: &Arguments) -> Form {
    arguments.files().iter().fold(Form::new(&arguments.json()), |mut form, (name, file)| {
        form.start_file(name, file.file_name(), file.media_type());
        form.content(file.content());
        form
    })
}

/// The value of the header `name`.
fn header_value(name: &HeaderName, value: &str) -> Result<HeaderValue, RequestError> {
    HeaderValue::try_from(value).map_err(|source| RequestError::Header {
        // Cloned because the error owns the name, which is a constant or shared.
        name: name.clone(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use crate::{
        http::{
            ApiEndpoint,
            RequestError,
            SiteProfile,
            Unsupported,
            operation::{ActionName, Arguments, ArgumentsError, Operation, Requirement, SiteReaction, StatusShow},
        },
        model::{CkanVersion, RawJson, ShapeError},
    };
    use http::{HeaderName, HeaderValue, header::USER_AGENT};
    use std::collections::BTreeMap;
    use url::Url;

    /// The address the tests send to.
    const BASE: &str = "https://data.example.org/portal";
    /// The token the tests send.
    const TOKEN: &str = "eyJhbGciOiJIUzI1NiJ9.e30.x";

    /// An action with any name, which needs CKAN 2.12 and spells its argument the way the site does.
    struct Renamed(&'static str);

    impl Operation for Renamed {
        type Output = RawJson;

        fn action(&self) -> ActionName {
            ActionName::from_static(self.0)
        }

        fn arguments(&self, site: &SiteProfile) -> Result<Arguments, ArgumentsError> {
            let name = if site.has_plugin("legacy") == Some(true) { "old_id" } else { "id" };
            Arguments::try_new(&BTreeMap::from([(name, 1)]))
        }

        fn requirement(&self) -> Requirement {
            Requirement::since(CkanVersion::new(2, 12, 0), SiteReaction::Misreads)
        }

        fn read(&self, result: RawJson) -> Result<RawJson, ShapeError> {
            Ok(result)
        }
    }

    fn endpoint() -> ApiEndpoint {
        ApiEndpoint::builder()
            .base_url(Url::parse(BASE).unwrap())
            .token(TOKEN.parse().unwrap())
            .build()
            .unwrap()
    }

    #[test]
    fn a_request_has_exactly_these_headers() {
        let endpoint = endpoint().with_header(USER_AGENT, HeaderValue::from_static("sync/1.0")).unwrap();
        let request = endpoint.request(&StatusShow::builder().build()).unwrap();
        let mut headers: Vec<_> = request.headers().iter().map(|(name, value)| (name.as_str(), value.to_str().unwrap())).collect();
        headers.sort_unstable();
        assert_eq!(
            headers,
            [
                ("accept", "application/json"),
                ("authorization", TOKEN),
                ("content-type", "application/json"),
                ("user-agent", "sync/1.0"),
            ]
        );
        assert_eq!(request.uri(), "https://data.example.org/portal/api/3/action/status_show");
    }

    #[test]
    fn the_token_goes_into_the_header_the_site_reads_and_into_no_other() {
        let custom = HeaderName::from_static("x-ckan-api-key");
        let endpoint = ApiEndpoint::builder()
            .base_url(Url::parse(BASE).unwrap())
            .token(TOKEN.parse().unwrap())
            .token_header(custom.clone())
            .build()
            .unwrap();
        let request = endpoint.request(&StatusShow::builder().build()).unwrap();
        let carrying: Vec<_> = request.headers().iter().filter(|(_, value)| *value == TOKEN).map(|(name, _)| name).collect();
        assert_eq!(carrying, [&custom]);
    }

    #[test]
    fn an_anonymous_call_has_no_header_for_a_token() {
        let request = endpoint().without_token().request(&StatusShow::builder().build()).unwrap();
        assert!(!request.headers().contains_key("authorization"));
    }

    #[test]
    fn neither_the_endpoint_nor_a_request_shows_the_token() {
        let endpoint = endpoint();
        let request = endpoint.request(&StatusShow::builder().build()).unwrap();
        for shown in [
            format!("{endpoint:?}"),
            format!("{endpoint:#?}"),
            format!("{request:?}"),
            format!("{request:#?}"),
        ] {
            assert!(!shown.contains(TOKEN), "{shown}");
        }
    }

    #[test]
    fn a_name_that_would_leave_the_path_of_the_actions_is_refused() {
        let endpoint = endpoint().with_profile(SiteProfile::builder().version(CkanVersion::new(2, 12, 0)).build());
        for name in ["", "..", "a/b", "a?b", "a b", "%2e%2e", "š"] {
            assert!(matches!(endpoint.request(&Renamed(name)), Err(RequestError::ActionName { .. })), "{name:?}");
        }
        assert!(endpoint.request(&Renamed("a-b_c1")).is_ok());
    }

    #[test]
    fn a_call_the_site_may_misread_becomes_no_request() {
        assert!(matches!(
            endpoint().request(&Renamed("rename")),
            Err(RequestError::Unsupported(Unsupported::UnknownRelease { .. }))
        ));
    }

    #[test]
    fn an_operation_spells_an_argument_as_the_site_takes_it() {
        let body = |plugins: &[&str]| {
            let profile = SiteProfile::builder()
                .version(CkanVersion::new(2, 12, 0))
                .plugins(plugins.iter().copied())
                .build();
            endpoint().with_profile(profile).request(&Renamed("rename")).unwrap().into_body()
        };
        assert_eq!(body(&["legacy"]), r#"{"old_id":1}"#);
        assert_eq!(body(&[]), r#"{"id":1}"#);
    }
}
