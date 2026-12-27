//! Checks the recorded answers as a whole: that none is missing, misplaced or invented, and that none holds a secret.

use crate::{
    lists::{ActionList, action_lists, excluded},
    release::in_repository,
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
};

/// What the recorder writes instead of a secret.
const REDACTED: &str = "[redacted]";

/// One request to a test site, and what the site answered.
#[derive(Debug, Deserialize)]
pub(crate) struct Exchange {
    pub(crate) release: String,
    /// The action called, or `None` if the request isn't a call to an action.
    pub(crate) action: Option<String>,
    /// What sets this call apart from the plain one for the same action.
    case: Option<String>,
    pub(crate) request: Value,
    pub(crate) response: Response,
}

/// A site's answer.
#[derive(Debug, Deserialize)]
pub(crate) struct Response {
    pub(crate) status: u16,
    pub(crate) content_type: String,
    /// The body, if it's JSON.
    #[serde(default)]
    pub(crate) body: Value,
    /// The body, if it's anything else.
    pub(crate) text: Option<String>,
}

impl Response {
    /// The result of a success, or `None` for an error.
    pub(crate) fn result(&self) -> Option<&Value> {
        (self.status == 200 && self.body["success"] == Value::Bool(true)).then(|| &self.body["result"])
    }

    /// The result of an answer that has to be a success.
    pub(crate) fn success(&self) -> &Value {
        self.result().expect("the answer is a success")
    }

    /// What the site calls the error, or `None` for a success and for an answer that isn't in CKAN's envelope.
    pub(crate) fn error_kind(&self) -> Option<&str> {
        self.body["error"]["__type"].as_str()
    }
}

/// Every recorded exchange of a release, by its file name without the extension.
pub(crate) fn recorded(release: &str) -> BTreeMap<String, Exchange> {
    let directory = in_repository("tests/fixtures").join(release);
    let files = fs::read_dir(&directory).unwrap_or_else(|error| panic!("{}: {error}", directory.display()));
    files
        .map(|file| {
            let path = file.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            let exchange = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            (path.file_stem().unwrap().to_string_lossy().into_owned(), exchange)
        })
        .collect()
}

/// The release's actions that get an operation, but whose plain call has no recorded success.
fn without_success<'list>(list: &'list ActionList, exchanges: &BTreeMap<String, Exchange>) -> Vec<&'list String> {
    let excluded = excluded();
    let succeeded = |name: &str| exchanges.get(name).is_some_and(|exchange| exchange.response.result().is_some());
    list.actions
        .keys()
        .filter(|name| !excluded.actions.contains_key(*name) && !succeeded(name))
        .collect()
}

/// Every text in a JSON value, each with the name of the member that holds it.
fn texts<'value>(member: &'value str, value: &'value Value, found: &mut Vec<(&'value str, &'value str)>) {
    match value {
        Value::String(text) => found.push((member, text)),
        Value::Array(items) => items.iter().for_each(|item| texts(member, item, found)),
        Value::Object(members) => members.iter().for_each(|(name, value)| texts(name, value, found)),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// Whether a text is a secret, judging by the member that holds it or by whether it looks like a CKAN token or a
/// password hash.
fn is_secret(member: &str, text: &str) -> bool {
    let named = matches!(
        member,
        "apikey" | "api_key" | "api_token" | "authorization" | "job_key" | "password_hash" | "reset_key" | "token"
    );
    (named && !text.is_empty() && text != REDACTED) || text.contains("eyJ") || text.contains("$pbkdf2")
}

#[test]
fn every_action_has_a_recorded_success_on_each_release_that_has_it() {
    for list in action_lists() {
        assert_eq!(
            without_success(&list, &recorded(&list.release)),
            Vec::<&String>::new(),
            "release {}",
            list.release
        );
    }
}

#[test]
fn no_release_answers_an_action_it_does_not_have() {
    for list in action_lists() {
        for (name, exchange) in recorded(&list.release) {
            let known = exchange.action.is_none_or(|action| list.actions.contains_key(&action));
            assert!(known || exchange.response.result().is_none(), "{name} of {}", list.release);
        }
    }
}

#[test]
fn each_fixture_is_named_after_its_action_and_case_and_holds_one_body() {
    for list in action_lists() {
        for (name, exchange) in recorded(&list.release) {
            assert_eq!(exchange.release, list.release, "{name}");
            let action = exchange.action.as_deref().unwrap_or("request");
            assert_eq!(name, exchange.case.map_or_else(|| action.to_owned(), |case| format!("{action}.{case}")));
            assert_eq!(exchange.response.body.is_null(), exchange.response.text.is_some(), "{name}");
            let is_json = exchange.response.content_type.starts_with("application/json");
            assert_eq!(is_json, exchange.response.text.is_none(), "{name}");
        }
    }
}

#[test]
fn each_release_has_a_recorded_answer_of_every_kind_of_error() {
    let kinds = [
        "Authorization Error",
        "Integrity Error",
        "Internal Server Error",
        "Not Found Error",
        "Search Connection Error",
        "Search Error",
        "Search Index Error",
        "Search Query Error",
        "Validation Error",
    ];
    for list in action_lists() {
        let exchanges = recorded(&list.release);
        let found: BTreeSet<&str> = exchanges.values().filter_map(|exchange| exchange.response.error_kind()).collect();
        assert_eq!(found, BTreeSet::from(kinds), "release {}", list.release);
        assert!(exchanges["no_such_action"].response.body.is_string());
        assert!(exchanges["request.bad-json"].response.body.is_string());
        assert!(
            exchanges["request.html-page"]
                .response
                .text
                .as_deref()
                .is_some_and(|text| text.starts_with("<!DOCTYPE html>"))
        );
    }
}

#[test]
fn no_fixture_holds_a_secret() {
    for list in action_lists() {
        for (name, exchange) in recorded(&list.release) {
            let mut found = Vec::new();
            texts("request", &exchange.request, &mut found);
            texts("body", &exchange.response.body, &mut found);
            found.extend(exchange.response.text.as_deref().map(|text| ("text", text)));
            let secrets: Vec<_> = found.into_iter().filter(|(member, text)| is_secret(member, text)).collect();
            assert!(secrets.is_empty(), "{name} of {}: {secrets:?}", list.release);
        }
    }
}

#[test]
fn a_token_an_api_key_and_a_password_hash_are_recognised_as_secrets() {
    assert!(is_secret("token", "anything"));
    assert!(is_secret("apikey", "0b1c"));
    assert!(is_secret("message", "the token eyJhbGciOiJIUzI1NiJ9.e30.x is invalid"));
    assert!(is_secret("stored", "$pbkdf2-sha512$25000$x"));
    assert!(!is_secret("token", REDACTED));
    assert!(!is_secret("name", "token"));
}
