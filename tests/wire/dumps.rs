//! Table dumps: the address each one is requested from on every release, and what the client makes of the answer.

use crate::portal::{TOKEN, answering, client};
use ckan::{
    client::ClientError,
    http::{
        ResponseError,
        SiteProfile,
        Unsupported,
        download::{DatastoreDump, DumpFormat},
        operation::{ArgumentName, CallPart},
    },
    model::CkanVersion,
    query::{
        filter::{Filter, field},
        sort::Order,
    },
};
use wiremock::ResponseTemplate;

/// A site with the plugin, on this minor release of CKAN 2.
fn release(minor: u16) -> SiteProfile {
    SiteProfile::builder().version(CkanVersion::new(2, minor, 0)).plugins(["datastore"]).build()
}

/// The arguments in the address the client requests for `dump`, or the part that the site doesn't support.
async fn asked(profile: SiteProfile, dump: DatastoreDump) -> Result<Vec<(String, String)>, CallPart> {
    let site = answering(ResponseTemplate::new(200).set_body_string("_id\r\n1\n")).await;
    match client(&site.uri()).with_profile(profile).datastore().dump(dump).send().await {
        Ok(file) => assert_eq!(file.content, "_id\r\n1\n"),
        Err(ClientError::Unsupported(
            Unsupported::OlderRelease { part, .. } | Unsupported::UnknownRelease { part, .. } | Unsupported::UnknownSpelling { part },
        )) => {
            assert_eq!(site.received_requests().await.unwrap().len(), 0);
            return Err(part);
        }
        Err(error) => panic!("{error:?}"),
    }
    let request = site.received_requests().await.unwrap().remove(0);
    assert_eq!((request.method.as_str(), request.url.path()), ("GET", "/datastore/dump/a%20b"));
    assert_eq!((request.headers["authorization"].to_str().unwrap(), request.body.len()), (TOKEN, 0));
    Ok(request.url.query_pairs().into_owned().collect())
}

/// The arguments in the form we compare them in.
fn pairs(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs.iter().map(|&(name, value)| (name.to_owned(), value.to_owned())).collect()
}

#[tokio::test]
async fn a_dump_is_asked_for_with_its_arguments_in_the_address() {
    let none: [&str; 0] = [];
    assert_eq!(asked(release(12), "a b".into()).await, Ok(vec![]));
    assert_eq!(asked(release(12), DatastoreDump::builder("a b").fields(none).build()).await, Ok(vec![]));
    let whole = DatastoreDump::builder("a b")
        .format(DumpFormat::Json)
        .filters(field("NO2 (µg/m³)").is("a&b=c"))
        .fields(["NO2 (µg/m³)", "$price"])
        .sort([Order::descending("$price").nulls_last()])
        .limit(5)
        .offset(10)
        .bom()
        .build();
    assert_eq!(
        asked(SiteProfile::unknown(), whole).await,
        Ok(pairs(&[
            ("format", "json"),
            ("filters", r#"{"NO2 (µg/m³)":"a&b=c"}"#),
            ("fields", "NO2 (µg/m³),$price"),
            ("sort", r#""$price" desc nulls last, "_id" asc"#),
            ("limit", "5"),
            ("offset", "10"),
            ("bom", "true"),
        ]))
    );
}

#[tokio::test]
async fn a_filter_of_a_dump_is_spelled_as_the_release_reads_it() {
    let filtered = |filter: Filter| DatastoreDump::builder("a b").filters(filter).build();
    let price = || filtered(field("$price").is(1) & field("_id").any_of([1, 2]));
    let plain = r#"{"$price":1,"_id":[1,2]}"#;
    let later = r#"{"$$price":1,"$and":[{"_id":[1,2]}]}"#;
    for (profile, filters) in [(release(10), plain), (release(11), plain), (release(12), later)] {
        assert_eq!(asked(profile, price()).await, Ok(pairs(&[("filters", filters)])));
    }
    // An older site answers with a page that doesn't say what's wrong.
    let filters = CallPart::Argument(ArgumentName::from("filters"));
    for spelled_by_release in [field("$price").is(1), field("_id").any_of([1, 2]), Filter::any_of([])] {
        assert_eq!(asked(SiteProfile::unknown(), filtered(spelled_by_release)).await, Err(filters.clone()));
    }
    assert!(asked(SiteProfile::unknown(), filtered(field("a").is(1))).await.is_ok());
    for filter in [field("a").gt(1), field("a").is(1) | field("a").is(2)] {
        for profile in [release(10), release(11), SiteProfile::unknown()] {
            assert_eq!(asked(profile, filtered(filter.clone())).await, Err(filters.clone()));
        }
        assert!(asked(release(12), filtered(filter)).await.is_ok());
    }
}

#[tokio::test]
async fn a_dump_that_the_site_does_not_send_is_an_error() {
    for status in [404, 500] {
        let page = ResponseTemplate::new(status).set_body_raw("<!DOCTYPE html>", "text/html; charset=utf-8");
        let site = answering(page).await;
        let datastore = client(&site.uri());
        let Err(ClientError::Response(ResponseError::NoFile { response })) = datastore.datastore().dump("a").send().await else {
            panic!("a page with status {status} is taken for a dump");
        };
        assert_eq!(response.status(), status);
    }
}
