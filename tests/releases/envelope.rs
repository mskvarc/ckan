//! Every recorded answer reads as what it is: a result with whatever is written next to it, or a typed error.

use crate::{
    recorded::{Exchange, recorded},
    release::supported,
    replay::response,
};
use ckan::{
    http::{
        ActionErrorKind,
        BodyError,
        ErrorSegment,
        ResponseError,
        SiteProfile,
        ValidationErrors,
        decode,
        operation::{ActionName, Arguments, ArgumentsError, Operation},
    },
    model::{InvalidJson, RawJson, RecordId, ShapeError},
};
use std::collections::BTreeMap;

/// Any action, with its result left as it is.
struct AnyAction;

impl Operation for AnyAction {
    type Output = RawJson;

    fn action(&self) -> ActionName {
        ActionName::from_static("any")
    }

    fn arguments(&self, _: &SiteProfile) -> Result<Arguments, ArgumentsError> {
        Ok(Arguments::none())
    }

    fn read(&self, result: RawJson) -> Result<RawJson, ShapeError> {
        Ok(result)
    }
}

/// CKAN's name for a kind of error.
fn name(kind: &ActionErrorKind) -> &str {
    match kind {
        ActionErrorKind::Validation(_) => "Validation Error",
        ActionErrorKind::Integrity => "Integrity Error",
        ActionErrorKind::Authorization => "Authorization Error",
        ActionErrorKind::NotFound => "Not Found Error",
        ActionErrorKind::SearchQuery => "Search Query Error",
        ActionErrorKind::Search => "Search Error",
        ActionErrorKind::SearchIndex => "Search Index Error",
        ActionErrorKind::SearchConnection => "Search Connection Error",
        ActionErrorKind::Internal => "Internal Server Error",
        ActionErrorKind::Other(_) | _ => panic!("{kind:?} is recorded on no site"),
    }
}

/// The error in a recorded answer.
fn error(exchange: &Exchange) -> ResponseError {
    decode(&AnyAction, response(exchange)).unwrap_err()
}

/// Every recorded exchange of every release.
fn everything() -> impl Iterator<Item = (String, Exchange)> {
    supported().into_iter().flat_map(|release| {
        let exchanges: BTreeMap<String, Exchange> = recorded(&release.name);
        exchanges
            .into_iter()
            .map(move |(name, exchange)| (format!("{name} of {}", release.name), exchange))
    })
}

/// The same recorded error from every release.
fn on_each(name: &str) -> Vec<ResponseError> {
    supported().iter().map(|release| error(&recorded(&release.name)[name])).collect()
}

fn validation(error: &ResponseError) -> &ValidationErrors {
    match error.action_error().map(|error| &error.kind) {
        Some(ActionErrorKind::Validation(errors)) => errors,
        other => panic!("{other:?} is no validation error"),
    }
}

#[test]
fn every_recorded_answer_reads_as_what_it_is() {
    let mut counted = BTreeMap::<&str, usize>::new();
    for (case, exchange) in everything() {
        let kind = exchange.response.error_kind();
        let found = match decode(&AnyAction, response(&exchange)) {
            Ok(_) => {
                assert!(exchange.response.result().is_some(), "{case}");
                "a result"
            }
            Err(ResponseError::Action { error, .. }) => {
                assert_eq!(Some(name(&error.kind)), kind, "{case}");
                let message = exchange.response.body["error"]["message"].as_str();
                assert_eq!(error.message.as_deref(), message, "{case}");
                "an error"
            }
            Err(ResponseError::BadRequest { message, .. }) => {
                assert_eq!(exchange.response.body, message, "{case}");
                "a refusal"
            }
            Err(ResponseError::NotCkan { .. }) => {
                assert!(exchange.response.text.is_some(), "{case}");
                "no answer of CKAN"
            }
            Err(other) => panic!("{case}: {other:?}"),
        };
        *counted.entry(found).or_default() += 1;
    }
    assert_eq!(counted.len(), 4, "{counted:?}");
}

#[test]
fn the_changed_records_are_read_from_the_one_release_that_names_them() {
    let changed = supported().into_iter().map(|release| {
        let exchange = &recorded(&release.name)["package_update"];
        let answered = decode(&AnyAction, response(exchange)).unwrap();
        assert_eq!(answered.help.unwrap().query(), Some("name=package_update"));
        let dataset = RecordId::from(exchange.response.body["result"]["id"].as_str().unwrap());
        answered.changed_entities.map(|changed| changed.of("packages") == [dataset])
    });
    assert_eq!(changed.collect::<Vec<_>>(), [None, None, Some(true)]);
}

#[test]
fn an_unknown_action_and_a_body_ckan_cannot_read_are_refused_in_a_text() {
    for name in ["no_such_action", "request.array", "request.bad-json"] {
        for error in on_each(name) {
            assert!(
                matches!(&error, ResponseError::BadRequest { message, .. } if message.starts_with("Bad request")),
                "{error:?}"
            );
            assert!(error.action_error().is_none());
        }
    }
}

#[test]
fn a_page_is_no_answer_of_ckan_and_keeps_its_status_media_type_and_text() {
    for error in on_each("request.html-page") {
        let ResponseError::NotCkan { media_type, source, response } = &error else {
            panic!("{error:?}");
        };
        assert_eq!(media_type.as_ref().unwrap().essence().to_string(), "text/html");
        assert_eq!(*source, BodyError::Json(InvalidJson::Syntax { position: 0 }));
        assert_eq!(response.status(), 405);
        assert!(response.body().starts_with(b"<!DOCTYPE html>"));
    }
}

#[test]
fn the_errors_of_a_dataset_have_the_path_to_each_field() {
    for error in on_each("package_create.invalid") {
        let errors = validation(&error);
        let paths: Vec<String> = errors.iter().map(|error| error.path.to_string()).collect();
        assert_eq!(paths, ["name", "owner_org", "resources[1].size"]);
        assert_eq!(errors.of(["owner_org"]), ["Organization does not exist"]);
        let size: [ErrorSegment; 3] = ["resources".into(), 1.into(), "size".into()];
        assert_eq!(errors.of(size), ["Invalid integer"]);
    }
}

#[test]
fn the_row_a_datastore_error_is_about_is_kept_beside_the_message() {
    let rows = ["_records_row", "records_row", "records_row"];
    for (error, row) in on_each("datastore_upsert.wrong-type").iter().zip(rows) {
        assert_eq!(validation(error).of([row]), ["0"]);
        assert_eq!(validation(error).of(["records"]), [r#"invalid input syntax for type integer: "many""#]);
    }
}

#[test]
fn a_validation_error_about_no_argument_has_a_message_of_its_own() {
    for error in on_each("config_option_update.unknown") {
        assert!(validation(&error).is_empty());
        assert_eq!(
            error.action_error().unwrap().message.as_deref(),
            Some("Configuration option(s) 'no.such.option' can not be updated")
        );
    }
}
