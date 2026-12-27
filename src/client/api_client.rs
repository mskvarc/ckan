//! The [`Client`]: the endpoint and transport behind every call, and the handles that hold the calls.

use crate::{
    client::{Answering, ClientError, DownloadStream, Downloading, Pages, ResultOnly, StreamingTransport, Transport, WithHead},
    http::{
        Answered,
        ApiEndpoint,
        ApiEndpointError,
        FileStream,
        RequestBody,
        SiteProfile,
        decode,
        download::Download,
        operation::{ArgumentName, Caller, Operation, Paged, StatusShow, StreamingCaller},
        redirect::redirected,
    },
    model::SecretToken,
    seal::Seal,
};
use bon::bon;
use bytes::Bytes;
use http::{HeaderName, HeaderValue, Request, Response, header::AUTHORIZATION};
use url::Url;

/// The most redirects the client follows for one call.
const MOST_REDIRECTS: usize = 10;

/// A client for one CKAN site.
///
/// ```
/// # #[cfg(feature = "reqwest")]
/// # fn main() -> anyhow::Result<()> {
/// use ckan::client::{Client, ReqwestTransport};
///
/// let client = Client::builder()
///     .base_url("https://data.example.org".parse()?)
///     .token("eyJhbGciOiJIUzI1NiJ9.e30.x".parse()?)
///     .transport(ReqwestTransport::try_default()?)
///     .build()?;
/// assert_eq!(
///     client.endpoint().base_url().as_str(),
///     "https://data.example.org/"
/// );
/// # Ok(())
/// # }
/// # #[cfg(not(feature = "reqwest"))]
/// # fn main() {}
/// ```
///
/// # The site's release
///
/// A new client knows nothing about its site. It sends every call that an older site would refuse with a clear error,
/// but none that an older site would misread. [`detect`](Self::detect) asks the site for its release and plugins. If
/// you know them already, set a [`SiteProfile`].
///
/// # Redirects
///
/// When a site redirects a call within its own origin, the client follows, with your token and the arguments. It never
/// sends the call to another origin: without the token it would be an anonymous call with different results, and the
/// arguments can be secret too. The call then fails with
/// [`ResponseError::Redirect`](crate::http::ResponseError::Redirect), which names the address. A portal that moved from
/// `http` to `https` is one example: use its new address.
///
/// # Making one client from another
///
/// A client never changes. [`with_token`](Self::with_token), [`with_profile`](Self::with_profile) and the others return
/// a new one with a clone of the transport. A clone of `ReqwestTransport` shares its connections. If your transport
/// isn't `Clone`, [`by_ref`](Self::by_ref) gives you a client that borrows it.
#[derive(Debug, Clone)]
pub struct Client<T, M = ResultOnly> {
    /// The site, who is calling, and what's known about the site.
    endpoint: ApiEndpoint,
    /// Carries the requests and responses.
    transport: T,
    /// What a call returns.
    answering: M,
}

#[bon]
impl<T: Transport> Client<T> {
    /// Builds a client for the site at `base_url`, such as `https://demo.ckan.org/`: the address without the API path.
    ///
    /// Without a `token` you're anonymous. `token_header` is the header that carries the token: `Authorization`, unless
    /// the site is configured to use another one. `profile` is what you know about the site.
    ///
    /// # Errors
    ///
    /// Returns [`ApiEndpointError`] when the address isn't that of a web site, when it has a query, a fragment or
    /// credentials, or when the token would go in a header the client sets itself.
    #[builder]
    pub fn new(
        base_url: Url,
        token: Option<SecretToken>,
        #[builder(default = AUTHORIZATION)] token_header: HeaderName,
        #[builder(default)] profile: SiteProfile,
        transport: T,
    ) -> Result<Client<T>, ApiEndpointError> {
        let endpoint = ApiEndpoint::builder()
            .base_url(base_url)
            .maybe_token(token)
            .token_header(token_header)
            .profile(profile)
            .build()?;
        Ok(Client {
            endpoint,
            transport,
            answering: ResultOnly,
        })
    }
}

impl<T: Transport, M: Answering> Client<T, M> {
    /// The site, who is calling, and what's known about the site.
    #[must_use]
    pub const fn endpoint(&self) -> &ApiEndpoint {
        &self.endpoint
    }

    /// Sends any operation, from the crate or your own, and reads the answer.
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::{
    ///     client::{Client, Transport},
    ///     http::operation::StatusShow,
    /// };
    ///
    /// async fn title<T: Transport>(client: &Client<T>) -> Result<String> {
    ///     let status = client.send(&StatusShow::builder().build()).await?;
    ///     Ok(status.site_title)
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] when the call isn't sent, when no response arrives, or when the response isn't the
    /// result of the call.
    pub async fn send<O: Operation + Sync>(&self, operation: &O) -> Result<M::Answer<O::Output>, ClientError<T::Error>> {
        Ok(M::answer(Seal::new(), self.answered(operation).await?))
    }

    /// Sends an operation and returns the result with everything that came with it.
    pub(super) async fn answered<O: Operation + Sync>(&self, operation: &O) -> Result<Answered<O::Output>, ClientError<T::Error>> {
        let request = self.endpoint.request(operation)?;
        let response = self.exchange(request).await.map_err(ClientError::Transport)?;
        decode(operation, response).map_err(ClientError::Response)
    }

    /// Sends a request and follows redirects as far as that's allowed.
    pub(super) async fn exchange(&self, request: Request<Bytes>) -> Result<Response<Bytes>, T::Error> {
        followed(request, |request| self.transport.send(request)).await
    }

    /// Downloads any file of the site that isn't an action's answer, with a download from the crate or your own.
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::{
    ///     client::{Client, Transport},
    ///     http::download::ResourceDownload,
    /// };
    ///
    /// async fn size<T: Transport>(client: &Client<T>) -> Result<usize> {
    ///     let readings = ResourceDownload::new("air-quality-2025", "a1b2");
    ///     Ok(client.download(readings).send().await?.content.len())
    /// }
    /// ```
    #[must_use]
    pub const fn download<D: Download>(&self, download: D) -> Downloading<'_, T, D, M> {
        Downloading::new(self, download)
    }

    /// Returns the same client over a borrowed transport, which is `Clone` even if the transport itself isn't.
    #[must_use]
    pub fn by_ref(&self) -> Client<&T, M> {
        Client {
            // Cloned because each client owns its endpoint.
            endpoint: self.endpoint.clone(),
            transport: &self.transport,
            answering: self.answering,
        }
    }
}

impl<T: Transport + Clone, M: Answering> Client<T, M> {
    /// Asks the site for its release and plugins, and returns a client that knows them.
    ///
    /// A site can hide its release from everyone but sysadmins, and some portals leave out their plugins. A few refuse
    /// this call altogether, with an error from the action or a page from a firewall, but answer other calls. The new
    /// client then keeps whatever this one already knew, or still doesn't know, and sends no call that an older site
    /// would misread. If you know the release, set it with [`with_profile`](Self::with_profile). To see the refusal
    /// itself, call [`status_show`](crate::client::Site::status_show).
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::client::{Client, Transport};
    ///
    /// async fn has_datastore<T: Transport + Clone>(client: &Client<T>) -> Result<bool> {
    ///     let client = client.detect().await?;
    ///     Ok(client.endpoint().profile().has_plugin("datastore") == Some(true))
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] when the `status_show` call fails for any reason other than the site refusing it.
    pub async fn detect(&self) -> Result<Client<T, M>, ClientError<T::Error>> {
        match self.answering_with(ResultOnly).send(&StatusShow::builder().build()).await {
            Ok(status) => Ok(self.with_profile(self.endpoint.profile().updated_from(&status))),
            // Cloned so that the new client knows what this one does.
            Err(ClientError::Response(error)) if error.is_refusal() => Ok(self.clone()),
            Err(error) => Err(error),
        }
    }

    /// Returns a client that takes `profile` as what's known about the site.
    #[must_use]
    pub fn with_profile(&self, profile: SiteProfile) -> Client<T, M> {
        self.with_endpoint(self.endpoint.clone().with_profile(profile))
    }

    /// Returns a client that uses `token`.
    #[must_use]
    pub fn with_token(&self, token: SecretToken) -> Client<T, M> {
        self.with_endpoint(self.endpoint.clone().with_token(token))
    }

    /// Returns an anonymous client.
    #[must_use]
    pub fn without_token(&self) -> Client<T, M> {
        self.with_endpoint(self.endpoint.clone().without_token())
    }

    /// Returns a client that sends the header `name: value` with every request.
    ///
    /// # Errors
    ///
    /// Returns [`ApiEndpointError::ReservedHeader`] for a header the client sets itself, including the one that carries
    /// the token.
    pub fn with_header(&self, name: HeaderName, value: HeaderValue) -> Result<Client<T, M>, ApiEndpointError> {
        Ok(self.with_endpoint(self.endpoint.clone().with_header(name, value)?))
    }

    /// Returns a client whose calls return an [`Answered`](crate::http::Answered): the result, what CKAN sends along
    /// with it, and the head of the response.
    ///
    /// ```
    /// use anyhow::Result;
    /// use ckan::client::{Client, Transport};
    ///
    /// async fn server<T: Transport + Clone>(client: &Client<T>) -> Result<Option<String>> {
    ///     let answered = client.with_heads().site().status_show().send().await?;
    ///     let server = answered.head.headers.get("server");
    ///     Ok(server
    ///         .map(|name| name.to_str().map(str::to_owned))
    ///         .transpose()?)
    /// }
    /// ```
    #[must_use]
    pub fn with_heads(&self) -> Client<T, WithHead> {
        self.answering_with(WithHead)
    }

    /// Returns a client for the same site and caller, whose calls return what `answering` says.
    fn answering_with<N: Answering>(&self, answering: N) -> Client<T, N> {
        Client {
            // Cloned because each client owns its endpoint and its transport. A clone of a transport shares whatever it
            // pools.
            endpoint: self.endpoint.clone(),
            transport: self.transport.clone(),
            answering,
        }
    }

    /// Returns a client with another endpoint, over a clone of the transport.
    fn with_endpoint(&self, endpoint: ApiEndpoint) -> Client<T, M> {
        Client {
            endpoint,
            // Cloned because each client owns its transport. A clone of a transport shares whatever it pools.
            transport: self.transport.clone(),
            answering: self.answering,
        }
    }
}

impl<T: StreamingTransport, M: Answering> Client<T, M> {
    /// Sends any operation and uploads `file` with it piece by piece, as the argument `argument`.
    ///
    /// The crate's builders for operations that take a file have `send_streaming()`, which calls this. This method is
    /// here for the actions of plugins.
    ///
    /// # Errors
    ///
    /// Returns [`ClientError`] when [`send`](Self::send) would. It's also an error if the site redirects the call,
    /// because the file can't be read a second time.
    pub async fn send_streaming<O: Operation + Sync>(
        &self,
        operation: &O,
        argument: impl Into<ArgumentName> + Send,
        file: FileStream,
    ) -> Result<M::Answer<O::Output>, ClientError<T::Error>> {
        let request = self.endpoint.streaming_request(operation, &argument.into(), file)?;
        let response = self.transport.send_streaming(request).await.map_err(ClientError::Transport)?;
        let response = DownloadStream::new(response).gathered(usize::MAX).await.map_err(ClientError::Transport)?;
        let answered = decode(operation, response).map_err(ClientError::Response)?;
        Ok(M::answer(Seal::new(), answered))
    }

    /// Sends a request for a file and follows redirects as far as that's allowed.
    pub(super) async fn streaming_exchange(&self, request: Request<Bytes>) -> Result<Response<T::Body>, T::Error> {
        followed(request, |request| self.transport.send_streaming(request.map(RequestBody::from))).await
    }
}

/// Sends a request with `send`, then again to wherever each response redirects it, as far as that's allowed.
async fn followed<B, E, F>(mut request: Request<Bytes>, send: impl Fn(Request<Bytes>) -> F) -> Result<Response<B>, E>
where
    F: Future<Output = Result<Response<B>, E>>,
{
    for _ in 0..MOST_REDIRECTS {
        // Cloned because a redirect sends the request again. The body is shared, not copied.
        let response = send(request.clone()).await?;
        match redirected(&request, &response) {
            Some(next) => request = next,
            None => return Ok(response),
        }
    }
    send(request).await
}

impl<'c, T: Transport, M: Answering> Caller for &'c Client<T, M> {
    type Answer<V> = M::Answer<V>;
    type Error = ClientError<T::Error>;
    type Pages<O: Paged> = Pages<'c, T, O, M>;

    fn call<O: Operation + Sync>(self, _: Seal, operation: &O) -> impl Future<Output = Result<M::Answer<O::Output>, ClientError<T::Error>>> + Send {
        self.send(operation)
    }

    fn pages<O: Paged>(self, _: Seal, operation: O) -> Pages<'c, T, O, M> {
        Pages::new(self, operation)
    }
}

impl<T: StreamingTransport, M: Answering> StreamingCaller for &Client<T, M> {
    fn call_streaming<O: Operation + Sync>(
        self,
        _: Seal,
        operation: &O,
        argument: ArgumentName,
        file: FileStream,
    ) -> impl Future<Output = Result<M::Answer<O::Output>, ClientError<T::Error>>> + Send {
        self.send_streaming(operation, argument, file)
    }
}
