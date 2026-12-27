//! A client against a scripted site: what the site takes for an expected call, and what the client makes of the answers.

/// Which requests meet an expectation, and what's reported.
#[cfg(test)]
#[path = "scripted/expectations.rs"]
mod expectations;

/// Errors and other answers, compared with those of a real site.
#[cfg(test)]
#[path = "scripted/answers.rs"]
mod answers;

/// Files going up and down.
#[cfg(test)]
#[path = "scripted/files.rs"]
mod files;

/// The site on a socket.
#[cfg(test)]
#[path = "scripted/server.rs"]
mod server;

/// A site and its clients.
#[cfg(test)]
mod site {
    use ckan::{
        client::{Client, Transport},
        http::{ApiEndpoint, SiteProfile},
        model::{CkanVersion, RawJson},
        scripted::{Expectation, Script, ScriptError, builders::ScriptBuilder},
    };
    use serde_json::Value;

    /// The site's address, which nobody listens on.
    pub(crate) const ADDRESS: &str = "https://data.example.org/portal";

    /// A site that runs CKAN 2.12.
    pub(crate) fn endpoint() -> ApiEndpoint {
        let profile = SiteProfile::builder().version(CkanVersion::new(2, 12, 0)).plugins(["datastore"]).build();
        ApiEndpoint::builder().base_url(ADDRESS.parse().unwrap()).profile(profile).build().unwrap()
    }

    /// A script with these expectations.
    pub(crate) fn try_script<'o>(expectations: impl IntoIterator<Item = Expectation<'o>>) -> Result<Script, ScriptError> {
        let script = Script::builder().endpoint(endpoint());
        expectations.into_iter().fold(script, ScriptBuilder::expectation).build()
    }

    /// A script with these expectations.
    pub(crate) fn script<'o>(expectations: impl IntoIterator<Item = Expectation<'o>>) -> Script {
        try_script(expectations).unwrap()
    }

    /// A client for the site, which knows what the site knows.
    pub(crate) fn client<T: Transport>(transport: T) -> Client<T> {
        Client::builder()
            .base_url(ADDRESS.parse().unwrap())
            .profile(endpoint().profile().clone())
            .transport(transport)
            .build()
            .unwrap()
    }

    /// JSON the way an answer has it.
    pub(crate) fn json(value: &Value) -> RawJson {
        RawJson::try_new(value).unwrap()
    }
}
