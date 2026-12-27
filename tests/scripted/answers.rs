use crate::site::{client, script};
use bytes::Bytes;
use ckan::{
    client::ClientError,
    http::{ActionErrorKind, ErrorPath, ErrorSegment, ResponseError, operation::PackageShow},
    scripted::{Answer, Expectation},
};
use http::{Request, Response, StatusCode};
use serde_json::Value;
use std::fs;

/// A real site's answer to a call that fails.
fn recorded(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/2.12/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let exchange: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    exchange["response"].clone()
}

/// What the site answers to `package_show` when the script says `answer`.
fn response(answer: Answer) -> Response<Bytes> {
    let show = PackageShow::builder("a").build();
    let script = script([Expectation::of(&show).answer(answer)]);
    let request = script.endpoint().request(&show).unwrap();
    script.respond(request)
}

#[test]
fn an_error_is_answered_as_ckan_answers_one_of_its_kind() {
    let table = [
        (ActionErrorKind::NotFound, "package_show.not-found"),
        (ActionErrorKind::Authorization, "package_show.not-authorized"),
        (ActionErrorKind::Internal, "vocabulary_delete.with-tags"),
        (ActionErrorKind::Search, "package_search.search"),
        (ActionErrorKind::SearchQuery, "package_search.search-query"),
        (ActionErrorKind::SearchConnection, "package_search.search-connection"),
        (ActionErrorKind::SearchIndex, "package_create.search-index"),
        (ActionErrorKind::Integrity, "package_create.integrity"),
    ];
    for (kind, name) in table {
        let recorded = recorded(name);
        let message = recorded["body"]["error"]["message"].as_str().unwrap();
        let response = response(Answer::error(kind, message));
        assert_eq!(response.status().as_u16(), recorded["status"], "{name}");
        assert_eq!(response.headers()["content-type"].to_str().unwrap(), recorded["content_type"], "{name}");
        let body: Value = serde_json::from_slice(response.body()).unwrap();
        assert_eq!(body["success"], false);
        assert_eq!(body["help"], "https://data.example.org/portal/api/3/action/help_show?name=package_show");
        for member in ["__type", "message"] {
            assert_eq!(body["error"][member], recorded["body"]["error"][member], "{name}");
        }
    }
}

#[test]
fn a_validation_error_is_nested_as_ckan_nests_it() {
    let recorded = recorded("package_create.invalid");
    let error = &recorded["body"]["error"];
    let segments: [ErrorSegment; 3] = ["resources".into(), 1.into(), "size".into()];
    let response = response(Answer::invalid([
        (ErrorPath::from("name"), error["name"][0].as_str().unwrap()),
        (ErrorPath::from("owner_org"), error["owner_org"][0].as_str().unwrap()),
        (ErrorPath::from_iter(segments), error["resources"][1]["size"][0].as_str().unwrap()),
    ]));
    let body: Value = serde_json::from_slice(response.body()).unwrap();
    assert_eq!((response.status().as_u16().into(), &body["error"]), (recorded["status"].clone(), error));
}

#[tokio::test]
async fn a_client_reads_the_error_that_was_scripted() {
    let show = PackageShow::builder("a").build();
    let kinds = [
        ActionErrorKind::Integrity,
        ActionErrorKind::Authorization,
        ActionErrorKind::NotFound,
        ActionErrorKind::SearchQuery,
        ActionErrorKind::Search,
        ActionErrorKind::SearchIndex,
        ActionErrorKind::SearchConnection,
        ActionErrorKind::Internal,
        ActionErrorKind::Other(Some("Rate Limit Error".to_owned())),
        ActionErrorKind::Other(None),
    ];
    for kind in kinds {
        let script = script([Expectation::of(&show).answer(Answer::error(kind.clone(), "No"))]);
        let error = client(&script).datasets().show("a").send().await.unwrap_err();
        let error = error.action_error().unwrap();
        assert_eq!((&error.kind, error.message.as_deref()), (&kind, Some("No")));
    }

    let several = Answer::invalid([("name", "Missing value"), ("title", "Too long"), ("name", "Too short")]);
    let script = script([Expectation::of(&show).answer(several)]);
    let error = client(&script).datasets().show("a").send().await.unwrap_err();
    let Some(ActionErrorKind::Validation(errors)) = error.kind() else {
        panic!("{error:?}");
    };
    assert_eq!(errors.of(["name"]), ["Missing value", "Too short"]);
    assert_eq!(errors.of(["title"]), ["Too long"]);
}

#[tokio::test]
async fn any_response_can_be_scripted_also_one_that_is_no_answer_of_ckan() {
    let show = PackageShow::builder("a").build();
    let page = Response::builder()
        .status(StatusCode::FORBIDDEN)
        .header("content-type", "text/html")
        .body(Bytes::from_static(b"<h1>Blocked</h1>"))
        .unwrap();
    let script = script([Expectation::of(&show).answer(Answer::response(page))]);
    let error = client(&script).datasets().show("a").send().await.unwrap_err();
    let ClientError::Response(error @ ResponseError::NotCkan { .. }) = error else {
        panic!("{error:?}");
    };
    assert_eq!(
        (error.response().status(), error.response().body().as_ref()),
        (StatusCode::FORBIDDEN, &b"<h1>Blocked</h1>"[..])
    );
}

#[test]
fn a_request_that_is_no_call_is_refused_and_kept() {
    let show = PackageShow::builder("a").build();
    let script = script([Expectation::of(&show).answer(Answer::error(ActionErrorKind::NotFound, "No"))]);
    let address = script.endpoint().request(&show).unwrap().uri().clone();
    let bodies: [(&str, &[u8]); 7] = [
        ("application/json", b"{"),
        ("text/plain", br#"{"id":"b"}"#),
        ("multipart/form-data; boundary=x", b""),
        ("multipart/form-data; boundary=x", b"--x\r\nno end"),
        ("multipart/form-data; boundary=x", b"--x\r\nno content\r\n\r\n--x--\r\n"),
        ("multipart/form-data; boundary=x", b"--x\r\nno; name=\"end\r\n\r\n1\r\n--x--\r\n"),
        ("multipart/form-data", br#"["a"]"#),
    ];
    for (media_type, body) in bodies {
        let request = Request::post(&address)
            .header("content-type", media_type)
            .body(Bytes::copy_from_slice(body))
            .unwrap();
        assert_eq!(script.respond(request).status(), StatusCode::BAD_REQUEST, "{media_type}");
    }
    let without_type = Request::post(&address).body(Bytes::from_static(br#"{"id":"a"}"#)).unwrap();
    assert_eq!(script.respond(without_type).status(), StatusCode::BAD_REQUEST);
    assert_eq!((script.received().len(), script.verify().unwrap_err().requests.len()), (8, 8));
}
