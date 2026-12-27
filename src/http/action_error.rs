//! The error an action answers with.

use crate::http::ValidationErrors;
use jstrict::{Object, Value as Json};

/// The member of an error that names its kind.
const KIND: &str = "__type";
/// The member of an error that describes it. It's text, unless an argument has this name.
const MESSAGE: &str = "message";

/// The error an action answers with: its kind, and what the site says about it.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can say more about an error.
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("{kind}{}", message.as_ref().map(|message| format!(": {message}")).unwrap_or_default())]
#[non_exhaustive]
pub struct ActionError {
    /// The kind of error.
    pub kind: ActionErrorKind,
    /// What the site says about it, in the site's language. Validation errors usually have none, since they have a
    /// message for each field.
    pub message: Option<String>,
}

/// The kind of an error, by the name CKAN gives it.
///
/// The HTTP status doesn't tell the kinds apart: CKAN answers with 409 for both a validation error and a search error,
/// and with 500 for three others.
///
/// The enum is `#[non_exhaustive]` because later CKAN releases can add kinds.
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display, derive_more::IsVariant)]
#[non_exhaustive]
pub enum ActionErrorKind {
    /// `Validation Error`: some arguments are missing or aren't valid.
    #[display("the arguments are not valid ({_0})")]
    Validation(ValidationErrors),
    /// `Integrity Error`: an argument has a shape CKAN can't take apart, such as text instead of a list.
    #[display("the arguments cannot be read")]
    Integrity,
    /// `Authorization Error`: you're not allowed to do this. You also get it when you're anonymous, or when the site
    /// doesn't know your token.
    #[display("not authorized")]
    Authorization,
    /// `Not Found Error`: there's no such record.
    #[display("not found")]
    NotFound,
    /// `Search Query Error`: the search server doesn't understand the query.
    #[display("the search query is not valid")]
    SearchQuery,
    /// `Search Error`: the search failed.
    #[display("the search failed")]
    Search,
    /// `Search Index Error`: the search index couldn't be updated.
    #[display("the search index could not be updated")]
    SearchIndex,
    /// `Search Connection Error`: the site can't reach its search server.
    #[display("the site does not reach its search server")]
    SearchConnection,
    /// `Internal Server Error`: the action failed and doesn't explain why. The site's log says more.
    #[display("internal error of the site")]
    Internal,
    /// Any other kind, by the name the site gives it, or `None` if it doesn't give one.
    #[display("{}", _0.as_deref().unwrap_or("an error without a name"))]
    Other(Option<String>),
}

impl ActionError {
    /// The error of this `kind`, with `message` as what the site says about it.
    #[cfg(feature = "scripted")]
    pub(crate) const fn new(kind: ActionErrorKind, message: Option<String>) -> ActionError {
        ActionError { kind, message }
    }

    /// This error as the `error` of an answer, which [`from_object`](Self::from_object) reads back.
    #[cfg(feature = "scripted")]
    pub(crate) fn to_object(&self) -> Object {
        let mut error = match &self.kind {
            ActionErrorKind::Validation(errors) => errors.to_fields(),
            ActionErrorKind::Integrity
            | ActionErrorKind::Authorization
            | ActionErrorKind::NotFound
            | ActionErrorKind::SearchQuery
            | ActionErrorKind::Search
            | ActionErrorKind::SearchIndex
            | ActionErrorKind::SearchConnection
            | ActionErrorKind::Internal
            | ActionErrorKind::Other(_) => Object::new(),
        };
        for (member, text) in [(MESSAGE, self.message.as_deref()), (KIND, self.kind.name())] {
            if let Some(text) = text {
                error.push(member, text);
            }
        }
        error
    }

    /// Reads the `error` of an answer.
    pub(crate) fn from_object(error: Object) -> ActionError {
        let mut name = None;
        let mut message = None;
        let mut fields = Object::new();
        for (key, value) in error {
            match (key.as_str(), value) {
                (KIND, Json::String(text)) => name = Some(text.into()),
                (MESSAGE, Json::String(text)) => message = Some(text.into()),
                (_, value) => fields.push(key, value),
            }
        }
        ActionError {
            kind: ActionErrorKind::from_name(name, fields),
            message,
        }
    }
}

impl ActionErrorKind {
    /// CKAN's name for the kind, or `None` for an error without a name.
    #[cfg(feature = "scripted")]
    pub(crate) fn name(&self) -> Option<&str> {
        Some(match self {
            Self::Validation(_) => "Validation Error",
            Self::Integrity => "Integrity Error",
            Self::Authorization => "Authorization Error",
            Self::NotFound => "Not Found Error",
            Self::SearchQuery => "Search Query Error",
            Self::Search => "Search Error",
            Self::SearchIndex => "Search Index Error",
            Self::SearchConnection => "Search Connection Error",
            Self::Internal => "Internal Server Error",
            Self::Other(name) => return name.as_deref(),
        })
    }

    /// The kind that CKAN calls `name`, with the fields if it's a validation error.
    fn from_name(name: Option<String>, fields: Object) -> ActionErrorKind {
        match name.as_deref() {
            Some("Validation Error") => ActionErrorKind::Validation(ValidationErrors::from_fields(fields)),
            Some("Integrity Error") => ActionErrorKind::Integrity,
            Some("Authorization Error") => ActionErrorKind::Authorization,
            Some("Not Found Error") => ActionErrorKind::NotFound,
            Some("Search Query Error") => ActionErrorKind::SearchQuery,
            Some("Search Error") => ActionErrorKind::Search,
            Some("Search Index Error") => ActionErrorKind::SearchIndex,
            Some("Search Connection Error") => ActionErrorKind::SearchConnection,
            Some("Internal Server Error") => ActionErrorKind::Internal,
            Some(_) | None => ActionErrorKind::Other(name),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        http::{ActionError, ActionErrorKind},
        model::RawJson,
    };

    fn error(text: &str) -> ActionError {
        ActionError::from_object(text.parse::<RawJson>().unwrap().into_json().try_into().unwrap())
    }

    #[test]
    fn a_kind_the_crate_does_not_know_keeps_its_name() {
        let limited = error(r#"{"__type": "Rate Limit Error", "message": "Slow down"}"#);
        assert_eq!(limited.kind, ActionErrorKind::Other(Some("Rate Limit Error".to_owned())));
        assert_eq!(limited.to_string(), "Rate Limit Error: Slow down");
        assert_eq!(error("{}").kind, ActionErrorKind::Other(None));
        assert_eq!(error("{}").to_string(), "an error without a name");
    }

    #[test]
    fn a_message_is_that_of_the_error_when_it_is_a_text_and_else_of_the_argument_of_this_name() {
        let whole = error(r#"{"__type": "Validation Error", "message": "Not a single statement"}"#);
        assert_eq!(whole.message.as_deref(), Some("Not a single statement"));
        assert!(matches!(&whole.kind, ActionErrorKind::Validation(errors) if errors.is_empty()));

        let argument = error(r#"{"__type": "Validation Error", "message": ["Missing value"]}"#);
        assert_eq!(argument.message, None);
        assert!(matches!(&argument.kind, ActionErrorKind::Validation(errors) if errors.of(["message"]) == ["Missing value"]));
    }

    #[test]
    fn an_error_names_its_kind_and_then_what_the_site_says() {
        let table = [
            (
                r#"{"__type": "Not Found Error", "message": "Not found: Dataset"}"#,
                "not found: Not found: Dataset",
            ),
            (
                r#"{"__type": "Validation Error", "name": ["Missing value"]}"#,
                "the arguments are not valid (name: Missing value)",
            ),
        ];
        for (answer, text) in table {
            assert_eq!(error(answer).to_string(), text);
        }
    }
}
