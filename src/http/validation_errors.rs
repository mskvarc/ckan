//! What's wrong with the arguments of a call, field by field.

use jstrict::{Object, Value as Json};
use std::fmt::{self, Display, Formatter};

/// One step from a document to a field in it.
///
/// The enum is exhaustive: JSON has no other way to hold a value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ErrorSegment {
    /// The member with this name in an object.
    Name(String),
    /// The item at this position in an array, counted from 0.
    Index(usize),
}

// There's no derive for this: the conversion from text is the only one that allocates.
impl From<&str> for ErrorSegment {
    fn from(name: &str) -> ErrorSegment {
        ErrorSegment::Name(name.to_owned())
    }
}

// There's no derive for this: a derived conversion covers every variant, or needs an attribute on each.
impl From<usize> for ErrorSegment {
    fn from(index: usize) -> ErrorSegment {
        ErrorSegment::Index(index)
    }
}

/// Where a field is: `name`, or `resources[1].size` for the size of the second resource.
///
/// ```
/// use ckan::http::{ErrorPath, ErrorSegment};
///
/// let size = ErrorPath::from_iter([
///     ErrorSegment::from("resources"),
///     ErrorSegment::from(1),
///     ErrorSegment::from("size"),
/// ]);
/// assert_eq!(size.to_string(), "resources[1].size");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ErrorPath(Vec<ErrorSegment>);

impl ErrorPath {
    /// The steps to the field, from the document down.
    #[must_use]
    pub fn segments(&self) -> &[ErrorSegment] {
        &self.0
    }
}

// There's no derive for this: a name on its own is the path to a field of the document itself.
impl From<&str> for ErrorPath {
    fn from(name: &str) -> ErrorPath {
        ErrorPath(vec![name.into()])
    }
}

impl<S: Into<ErrorSegment>> FromIterator<S> for ErrorPath {
    fn from_iter<I: IntoIterator<Item = S>>(segments: I) -> ErrorPath {
        ErrorPath(segments.into_iter().map(Into::into).collect())
    }
}

// No derive can join the steps with a separator that depends on their kind.
impl Display for ErrorPath {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.iter().enumerate().try_for_each(|(position, segment)| match segment {
            ErrorSegment::Index(index) => write!(formatter, "[{index}]"),
            ErrorSegment::Name(name) if position == 0 => formatter.write_str(name),
            ErrorSegment::Name(name) => write!(formatter, ".{name}"),
        })
    }
}

/// What a site says about one field.
///
/// The struct is `#[non_exhaustive]` because later CKAN releases can say more about a field.
#[derive(Debug, Clone, PartialEq, Eq, Hash, derive_more::Display)]
#[display("{path}: {}", messages.join(", "))]
#[non_exhaustive]
pub struct FieldError {
    /// The field.
    pub path: ErrorPath,
    /// The messages, in the site's language. A value that isn't text, such as the number of the row a `DataStore` error
    /// is about, is written as JSON.
    pub messages: Vec<String>,
}

/// What's wrong with the arguments of a call, field by field, in the order the site sent it.
///
/// CKAN nests a dataset's errors the way the dataset itself is nested. Here each error has the path to its field:
///
/// ```
/// use bytes::Bytes;
/// use ckan::http::{ActionErrorKind, ErrorSegment, ResponseError, decode, operation::StatusShow};
/// use http::Response;
///
/// # let body = concat!(
/// #     r#"{"success": false, "error": {"__type": "Validation Error", "name": ["Missing value"], "#,
/// #     r#""resources": [{}, {"size": ["Invalid integer"]}]}}"#
/// # );
/// # let response = Response::builder().status(409).body(Bytes::from(body))?;
/// # let failed = decode(&StatusShow::builder().build(), response);
/// # let Err(ResponseError::Action { error, .. }) = failed else { return Ok(()) };
/// # let ActionErrorKind::Validation(errors) = &error.kind else { return Ok(()) };
/// assert_eq!(errors.of(["name"]), ["Missing value"]);
/// let size: [ErrorSegment; 3] = ["resources".into(), 1.into(), "size".into()];
/// assert_eq!(errors.of(size), ["Invalid integer"]);
/// assert_eq!(
///     errors.to_string(),
///     "name: Missing value; resources[1].size: Invalid integer"
/// );
/// # Ok::<(), anyhow::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ValidationErrors(Vec<FieldError>);

impl ValidationErrors {
    /// The errors of each field, in the order the site sent them.
    pub fn iter(&self) -> impl Iterator<Item = &FieldError> {
        self.0.iter()
    }

    /// The messages about the field at `path`. There are none if the site has nothing against it.
    pub fn of(&self, path: impl IntoIterator<Item = impl Into<ErrorSegment>>) -> &[String] {
        let path = ErrorPath::from_iter(path);
        self.0.iter().find(|error| error.path == path).map_or(&[], |error| &error.messages)
    }

    /// Whether the site didn't name any field.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The members of an error with these fields, nested the way the document is. In a list, each item without an error
    /// is an empty object, as CKAN writes it.
    #[cfg(feature = "scripted")]
    pub(crate) fn to_fields(&self) -> Object {
        let mut fields = Json::Object(Object::new());
        for error in &self.0 {
            let messages = error.messages.iter().map(String::as_str).collect();
            place(&mut fields, error.path.segments(), Json::Array(messages));
        }
        Object::try_from(fields).unwrap_or_default()
    }

    /// Reads the members of an error, each of them a field.
    pub(crate) fn from_fields(fields: Object) -> ValidationErrors {
        let mut errors = Vec::new();
        collect_members(&[], fields, &mut errors);
        ValidationErrors(errors)
    }
}

// No derive can join the fields into one text.
impl Display for ValidationErrors {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.0.iter().enumerate().try_for_each(|(position, error)| {
            let separator = if position == 0 { "" } else { "; " };
            write!(formatter, "{separator}{error}")
        })
    }
}

// No derive can collect the messages of each field.
impl<P: Into<ErrorPath>, M: Into<String>> FromIterator<(P, M)> for ValidationErrors {
    /// The errors of these fields, each with one message. A field that's there more than once has several.
    fn from_iter<I: IntoIterator<Item = (P, M)>>(fields: I) -> ValidationErrors {
        let mut errors: Vec<FieldError> = Vec::new();
        for (path, message) in fields {
            let path = path.into();
            match errors.iter_mut().find(|error| error.path == path) {
                Some(error) => error.messages.push(message.into()),
                None => errors.push(FieldError {
                    path,
                    messages: vec![message.into()],
                }),
            }
        }
        ValidationErrors(errors)
    }
}

/// Puts `value` where `path` leads from `document`, and creates whatever is missing on the way.
#[cfg(feature = "scripted")]
fn place(document: &mut Json, path: &[ErrorSegment], value: Json) {
    match path.split_first() {
        None => *document = value,
        Some((ErrorSegment::Name(name), rest)) => {
            if document.as_object().is_none() {
                *document = Json::Object(Object::new());
            }
            if let Json::Object(members) = document {
                place(members.get_last_or_insert_with(name, || Json::Null), rest, value);
            }
        }
        Some((ErrorSegment::Index(index), rest)) => {
            if document.as_array().is_none() {
                *document = Json::Array(Vec::new().into());
            }
            if let Json::Array(items) = document {
                while items.len() <= *index {
                    items.push(Json::Object(Object::new()));
                }
                if let Some(item) = items.get_mut(*index) {
                    place(item, rest, value);
                }
            }
        }
    }
}

/// The path to what `segment` leads to from `parent`.
fn below(parent: &[ErrorSegment], segment: ErrorSegment) -> Vec<ErrorSegment> {
    parent.iter().cloned().chain([segment]).collect()
}

/// Collects the errors of each member of the object at `path`.
fn collect_members(path: &[ErrorSegment], members: Object, errors: &mut Vec<FieldError>) {
    for (name, value) in members {
        collect(below(path, ErrorSegment::Name(name.into())), value, errors);
    }
}

/// Collects the errors of the field at `path`: its own messages, and the errors of the fields in it.
fn collect(path: Vec<ErrorSegment>, value: Json, errors: &mut Vec<FieldError>) {
    match value {
        Json::Object(members) => collect_members(&path, members, errors),
        Json::Array(items) => {
            let (nested, messages): (Vec<_>, Vec<_>) = items
                .into_iter()
                .enumerate()
                .partition(|(_, item)| matches!(item, Json::Object(_) | Json::Array(_)));
            if !messages.is_empty() {
                errors.push(FieldError {
                    // Cloned because the errors inside the field have the same path in front of their own.
                    path: ErrorPath(path.clone()),
                    messages: messages.into_iter().map(|(_, message)| message_text(message)).collect(),
                });
            }
            for (index, item) in nested {
                collect(below(&path, ErrorSegment::Index(index)), item, errors);
            }
        }
        scalar @ (Json::Null | Json::Bool(_) | Json::Number(_) | Json::String(_)) => errors.push(FieldError {
            path: ErrorPath(path),
            messages: vec![message_text(scalar)],
        }),
    }
}

/// A message as text: the message itself, or its JSON when it isn't text.
fn message_text(message: Json) -> String {
    match message {
        Json::String(text) => text.into(),
        other @ (Json::Null | Json::Bool(_) | Json::Number(_) | Json::Array(_) | Json::Object(_)) => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use crate::{http::ValidationErrors, model::RawJson};

    fn errors(fields: &str) -> ValidationErrors {
        let fields = fields.parse::<RawJson>().unwrap().into_json().try_into().unwrap();
        ValidationErrors::from_fields(fields)
    }

    #[test]
    fn every_shape_a_site_answers_with_has_a_path_and_its_messages() {
        let table = [
            (r#"{"id": ["Missing value"]}"#, "id: Missing value"),
            (r#"{"id": ["Missing value", "Not found"]}"#, "id: Missing value, Not found"),
            (r#"{"records": ["not a number"], "records_row": 0}"#, "records: not a number; records_row: 0"),
            (
                r#"{"info": {"statement": ["SELECT"], "params": [null]}}"#,
                "info.statement: SELECT; info.params: null",
            ),
            (r#"{"resources": [{}, {"size": ["Invalid integer"]}]}"#, "resources[1].size: Invalid integer"),
            (r#"{"tags": ["Too many", {"name": ["Too short"]}]}"#, "tags: Too many; tags[1].name: Too short"),
            (r#"{"fields": [[{"id": ["Reserved"]}]]}"#, "fields[0][0].id: Reserved"),
        ];
        for (answer, text) in table {
            assert_eq!(errors(answer).to_string(), text);
        }
    }

    #[test]
    fn a_field_without_an_error_has_no_messages() {
        let errors = errors(r#"{"resources": [{}, {"size": ["Invalid integer"]}]}"#);
        assert_eq!(errors.of(["name"]), Vec::<String>::new());
        assert_eq!(errors.of(["resources"]), Vec::<String>::new());
        assert_eq!(errors.iter().count(), 1);
        assert!(!errors.is_empty());
    }
}
