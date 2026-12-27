//! The client over `reqwest` against a mock server: what reaches the wire, and what the client makes of the answer.

/// Redirects, and who gets the token.
#[cfg(test)]
#[path = "wire/redirects.rs"]
mod redirects;

/// Requests and answers without a redirect.
#[cfg(test)]
#[path = "wire/exchanges.rs"]
mod exchanges;

/// Uploading and downloading files.
#[cfg(test)]
#[path = "wire/files.rs"]
mod files;

/// Table dumps.
#[cfg(test)]
#[path = "wire/dumps.rs"]
mod dumps;

/// Lists that are read page by page.
#[cfg(test)]
#[path = "wire/pages.rs"]
mod pages;

/// Reads the form that carries a call with a file.
#[cfg(test)]
#[path = "support/form.rs"]
mod form;

/// Clients for a mock server, and its answers.
#[cfg(test)]
mod portal {
    use ckan::client::{Client, ReqwestTransport};
    use serde_json::json;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

    /// The token the clients send.
    pub(crate) const TOKEN: &str = "eyJhbGciOiJIUzI1NiJ9.e30.x";

    /// A client with the token.
    pub(crate) fn client(address: &str) -> Client<ReqwestTransport> {
        Client::builder()
            .base_url(address.parse().unwrap())
            .token(TOKEN.parse().unwrap())
            .transport(ReqwestTransport::try_default().unwrap())
            .build()
            .unwrap()
    }

    /// The answer to `status_show`.
    pub(crate) fn status() -> ResponseTemplate {
        ResponseTemplate::new(200).set_body_json(json!({
            "help": "https://data.example.org/api/3/action/help_show?name=status_show",
            "success": true,
            "result": {
                "site_title": "Open data",
                "site_description": "",
                "site_url": "https://data.example.org",
                "locale_default": "en",
                "extensions": ["activity"],
            },
        }))
    }

    /// A server that answers every request with `answer`.
    pub(crate) async fn answering(answer: ResponseTemplate) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(any()).respond_with(answer).mount(&server).await;
        server
    }
}
