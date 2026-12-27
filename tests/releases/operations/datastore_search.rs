//! Operations that read a table.

use crate::{
    operations::profile,
    recorded::Exchange,
    release::supported,
    replay::{Replay, assert_request, assert_whole_but_for_nulls, exchanges, read, replayed, sent},
};
use ckan::{
    http::{
        ApiEndpoint,
        RequestError,
        ResponseError,
        SiteProfile,
        Unsupported,
        operation::{
            ArgumentName,
            CallPart,
            DatastoreInfo,
            DatastoreSearch,
            DatastoreSearchCsv,
            DatastoreSearchLists,
            DatastoreSearchSql,
            DatastoreSearchTsv,
            Operation,
        },
    },
    model::{FieldType, Record, TableType, TextSearch},
    query::{
        filter::{SearchFilter, field},
        sort::Order,
    },
};
use serde::Deserialize;
use serde_json::{Value, json};

/// The recorded result, with a single name for each field type where CKAN has two.
fn with_one_name_for_each_type(result: &Value) -> Value {
    let mut result = result.clone();
    for field in result["fields"].as_array_mut().unwrap() {
        let name = match field["type"].as_str().unwrap() {
            "int" => "int4",
            "float" => "float8",
            "nested" => "json",
            other => other,
        };
        field["type"] = json!(name);
    }
    result
}

/// The table a recorded search is about.
fn table(exchange: &Exchange) -> &str {
    sent(exchange, "/body/resource_id")
}

/// The station of each record.
fn stations(records: &[Record]) -> Vec<String> {
    #[derive(Deserialize)]
    struct Named {
        station: String,
    }
    records.iter().map(|record| record.read::<Named>().unwrap().station).collect()
}

/// The part of a call that a site doesn't support.
fn unsupported<O: Operation>(profile: SiteProfile, operation: &O) -> Option<CallPart> {
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).profile(profile);
    match endpoint.build().unwrap().request(operation) {
        Ok(_) => None,
        Err(RequestError::Unsupported(Unsupported::OlderRelease { part, .. } | Unsupported::UnknownRelease { part, .. })) => Some(part),
        Err(error) => panic!("{error:?}"),
    }
}

/// The exchange `name`, from the releases that take it.
fn accepted(name: &str) -> impl Iterator<Item = Exchange> {
    exchanges(name).into_iter().filter(|exchange| exchange.response.status == 200)
}

#[test]
fn a_table_is_read_with_its_fields_and_their_types() {
    for exchange in exchanges("datastore_search") {
        let found = replayed(&DatastoreSearch::builder(table(&exchange)).build(), &exchange);
        assert_whole_but_for_nulls(&found, &with_one_name_for_each_type(exchange.response.success()));
        assert_eq!((found.total, found.limit, found.records.len()), (Some(4), Some(100), 4));
        assert_eq!(found.total_was_estimated, (exchange.release != "2.12").then_some(false));
        let types: Vec<_> = found.fields.iter().map(|field| field.field_type.clone()).collect();
        assert_eq!(
            types,
            [
                FieldType::Integer,
                FieldType::Text,
                FieldType::Numeric,
                FieldType::Integer,
                FieldType::Timestamp,
                FieldType::Json,
                FieldType::TextArray
            ]
        );
        assert_eq!(found.fields[1].info.as_ref().unwrap().label.as_deref(), Some("Station"));
        assert_eq!(found.records[1].get("reading").unwrap().to_string(), "2.25");
        assert_eq!(found.records[2].get("labels").unwrap().to_string(), "null");
        assert_eq!(stations(&found.records), ["North", "South", "East", "West"]);
    }
    for exchange in exchanges("datastore_search.alias") {
        let found = replayed(&DatastoreSearch::builder("seeded_readings").limit(0).build(), &exchange);
        assert_eq!((found.records.len(), found.total, found.limit), (0, Some(4), Some(0)));
    }
}

#[test]
fn every_argument_of_a_search_is_sent_as_ckan_takes_it() {
    for exchange in exchanges("datastore_search.narrowed") {
        let search = DatastoreSearch::builder(table(&exchange))
            .filters(field("station").any_of(["North", "South"]))
            .q(TextSearch::in_fields([("station", "nort:*")]))
            .with_operators()
            .language("english")
            .distinct()
            .limit(2)
            .offset(0)
            .fields(["station", "count"])
            .sort([Order::ascending("station"), Order::descending("count").nulls_last()])
            .without_total();
        let found = replayed(&search.build(), &exchange);
        assert_eq!((stations(&found.records), found.total), (vec!["North".to_owned()], None));
    }
    for exchange in exchanges("datastore_search.ranked") {
        let found = replayed(&DatastoreSearch::builder(table(&exchange)).q("north").build(), &exchange);
        let last = found.fields.last().unwrap();
        assert_eq!((last.id.as_str(), &last.field_type), ("rank", &FieldType::Float));
        assert!(found.records[0].get("rank").is_some());
    }
    for exchange in exchanges("datastore_search.full-text") {
        let found = replayed(&DatastoreSearch::builder(table(&exchange)).full_text("North").build(), &exchange);
        assert_eq!(stations(&found.records), ["North"]);
    }
}

#[test]
fn each_format_has_the_records_in_a_type_of_its_own() {
    for exchange in exchanges("datastore_search.lists") {
        let found = replayed(&DatastoreSearchLists::builder(table(&exchange)).build(), &exchange);
        assert_whole_but_for_nulls(&found, &with_one_name_for_each_type(exchange.response.success()));
        assert_eq!((found.records.len(), found.records[0].len()), (4, found.fields.len()));
        assert_eq!(found.records[1][2].to_string(), "2.25");
    }
    for exchange in exchanges("datastore_search.csv") {
        let found = replayed(&DatastoreSearchCsv::builder(table(&exchange)).build(), &exchange);
        assert_whole_but_for_nulls(&found, &with_one_name_for_each_type(exchange.response.success()));
        let first = found.records.as_str().lines().next().unwrap();
        assert!(first.starts_with("1,North,1.5,1,2025-01-01T00:00:00"), "{first}");
    }
    for exchange in exchanges("datastore_search.tsv") {
        let found = replayed(&DatastoreSearchTsv::builder(table(&exchange)).build(), &exchange);
        assert_whole_but_for_nulls(&found, &with_one_name_for_each_type(exchange.response.success()));
        let first = found.records.as_str().lines().next().unwrap();
        assert!(first.starts_with("1\tNorth\t1.5\t1\t2025-01-01T00:00:00"), "{first}");
    }
}

#[test]
fn the_filters_of_2_12_find_their_records() {
    let count = || field("count");
    for exchange in accepted("datastore_search.range") {
        let search = DatastoreSearch::builder(table(&exchange)).filters(count().gte(2) & count().lt(4));
        assert_eq!(stations(&replayed(&search.build(), &exchange).records), ["South", "East"]);
    }
    let either = || [field("station").is("North"), count().gt(3)];
    for exchange in accepted("datastore_search.or") {
        let [first, second] = either();
        let search = DatastoreSearch::builder(table(&exchange)).filters(first | second);
        assert_eq!(stations(&replayed(&search.build(), &exchange).records), ["North", "West"]);
    }
    for exchange in accepted("datastore_search.list-of-filters") {
        let search = DatastoreSearch::builder(table(&exchange)).filters(either());
        assert_eq!(stations(&replayed(&search.build(), &exchange).records), ["North", "West"]);
    }
}

#[test]
fn a_filter_goes_only_to_a_site_that_reads_it() {
    let filters: Option<CallPart> = Some(CallPart::Argument(ArgumentName::from("filters")));
    let count = || field("count");
    let plain = count().is(1) & field("station").any_of(["North", "South"]);
    let ranged = count().gte(2);
    let joined = count().is(1) | count().is(2);
    let list = [count().is(1), count().is(2)];
    let search = |filters: SearchFilter| DatastoreSearch::builder("a").filters(filters).build();
    for release in supported() {
        let is_new = release.name == "2.12";
        let of = |filters: SearchFilter| unsupported(profile(&release), &search(filters));
        assert_eq!(of(plain.clone().into()), None);
        for later in [ranged.clone().into(), joined.clone().into(), list.clone().into()] {
            assert_eq!(of(later), filters.clone().filter(|_| !is_new), "{}", release.name);
        }
    }
    // An older site refuses `$or` with an error that names it, but it fails on a range or finds nothing.
    let unknown = |filters: SearchFilter| unsupported(SiteProfile::unknown(), &search(filters));
    assert_eq!(unknown(plain.into()), None);
    assert_eq!(unknown(joined.into()), None);
    assert_eq!(unknown(ranged.into()), filters);
    assert_eq!(unknown(list.into()), filters);
}

#[test]
fn a_field_whose_name_starts_with_a_dollar_is_spelled_as_the_site_reads_it() {
    let search = |table: &str| DatastoreSearch::builder(table).filters(field("$price").is(1.5)).build();
    let (mut releases, spelled) = (Vec::new(), ["datastore_search.dollar", "datastore_search.doubled-dollar"]);
    for exchange in spelled.into_iter().flat_map(accepted) {
        let found = replayed(&search(table(&exchange)), &exchange);
        assert_eq!(found.records.len(), 1);
        releases.push(exchange.release);
    }
    assert_eq!(releases, ["2.10", "2.11", "2.12"]);
    // A site of unknown release gets the spelling of 2.12, and an older one refuses that.
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).build().unwrap();
    let request = endpoint.request(&search("a")).unwrap();
    assert_eq!(request.body(), r#"{"resource_id":"a","filters":{"$$price":1.5}}"#);
}

#[test]
fn a_table_can_have_fields_of_any_name() {
    for exchange in exchanges("datastore_search.odd-names") {
        let found = replayed(&DatastoreSearch::builder(table(&exchange)).build(), &exchange);
        assert_whole_but_for_nulls(&found, &with_one_name_for_each_type(exchange.response.success()));
        let first = &found.records[0];
        let written: Vec<_> = first.iter().map(|(field, value)| format!("{field}={value}")).collect();
        assert_eq!(written, ["_id=1", "$price=1.5", "total=7", r#"records="x""#, r#"a,b="first""#]);
        assert_eq!(found.total, Some(2));
    }
    for exchange in exchanges("datastore_search.odd-names-in-order") {
        let search = DatastoreSearch::builder(table(&exchange))
            .fields(["a,b", "$price"])
            .sort([Order::descending("a,b"), Order::ascending("$price")]);
        let found = replayed(&search.build(), &exchange);
        assert_eq!(found.records[0].get("a,b").unwrap().to_string(), r#""second""#);
    }
}

#[test]
fn a_name_that_ckan_uses_itself_spoils_the_records_but_not_the_lists() {
    for exchange in exchanges("datastore_search.clashing-names") {
        let search = DatastoreSearch::builder(table(&exchange)).build();
        assert_request(&search, &exchange);
        assert!(matches!(read(&search, &exchange), Err(ResponseError::Result { .. })), "{}", exchange.release);
    }
    for exchange in exchanges("datastore_search.clashing-names-as-lists") {
        let found = replayed(&DatastoreSearchLists::builder(table(&exchange)).build(), &exchange);
        let values: Vec<_> = found.records[0].iter().map(ToString::to_string).collect();
        assert_eq!(values, ["1", "1", "2"]);
    }
}

#[test]
fn a_search_says_where_the_next_page_starts() {
    for exchange in accepted("datastore_search.next-page") {
        let search = DatastoreSearch::builder(table(&exchange)).limit(2).include_next_page().build();
        let found = replayed(&search, &exchange);
        assert_eq!(serde_json::to_value(&found.next_page).unwrap(), json!({ "_id": { "gt": 2 } }));
        for release in supported() {
            let needed = (release.name != "2.12").then(|| CallPart::Argument(ArgumentName::from("include_next_page")));
            assert_eq!(unsupported(profile(&release), &search), needed);
        }
        assert_eq!(unsupported(SiteProfile::unknown(), &search), None);
    }
}

/// The bodies of the first three calls when walking through a table on the site that gave the answer, sorted by `sort`
/// if there is one.
async fn walk(exchange: &Exchange, sort: Option<Order>) -> Vec<Value> {
    let (client, replay) = Replay::client(exchange);
    let release = supported().into_iter().find(|release| release.name == exchange.release).unwrap();
    let client = client.with_profile(profile(&release));
    let search = client.datastore().search("a").limit(2).offset(1).filters(field("b").is("c"));
    let mut pages = search.maybe_sort(sort.map(|sort| [sort])).pages();
    for _ in 0..3 {
        pages.next().await.unwrap().unwrap();
    }
    let requests = replay.requests().into_iter();
    requests.map(|request| serde_json::from_slice(request.body()).unwrap()).collect()
}

#[tokio::test]
async fn a_walk_through_a_table_starts_each_page_after_the_last_record_on_2_12() {
    for exchange in accepted("datastore_search.next-page") {
        // The start of a page replaces the previous one, and only the first page counts the records.
        let first = json!({ "resource_id": "a", "filters": { "b": "c" }, "limit": 2, "offset": 1, "sort": [r#""_id" asc"#],
            "include_next_page": true });
        let next = json!({ "resource_id": "a", "filters": { "b": "c", "_id": { "gt": 2 } }, "limit": 2, "sort": [r#""_id" asc"#],
            "include_total": false, "include_next_page": true });
        assert_eq!(walk(&exchange, None).await, [first, next.clone(), next]);
    }
}

#[tokio::test]
async fn a_walk_through_a_table_leaves_out_the_records_it_had_on_an_older_site_or_in_another_order() {
    for mut exchange in exchanges("datastore_search") {
        // The recorded answer has four records, which is only a whole page when the limit is four too.
        exchange.response.body["result"]["limit"] = json!(4);
        let by_field = walk(&exchange, Some(Order::descending("d"))).await;
        let sort = json!([r#""d" desc"#, r#""_id" asc"#]);
        assert_eq!(
            by_field[0],
            json!({ "resource_id": "a", "filters": { "b": "c" }, "limit": 2, "offset": 1, "sort": sort })
        );
        assert_eq!(by_field.iter().map(|body| &body["offset"]).collect::<Vec<_>>(), [1, 5, 9]);
        assert!(by_field[1..].iter().all(|body| body["sort"] == sort && body["include_total"] == false));
        if exchange.release != "2.12" {
            let by_id = walk(&exchange, None).await;
            assert_eq!(by_id.iter().map(|body| &body["offset"]).collect::<Vec<_>>(), [1, 5, 9]);
            assert!(
                by_id
                    .iter()
                    .all(|body| body.get("include_next_page").is_none() && body["sort"] == json!([r#""_id" asc"#]))
            );
        }
    }
}

#[tokio::test]
async fn a_walk_through_a_table_ends_with_a_page_that_is_not_full() {
    // The recorded answer has a limit of 100 and four records.
    for exchange in exchanges("datastore_search") {
        let (client, replay) = Replay::client(&exchange);
        assert_eq!(client.datastore().search("a").pages().try_collect().await.unwrap().len(), 4);
        // The site's release isn't known here, so the client doesn't ask for anything an older one refuses.
        let requests = replay.requests();
        assert_eq!(
            (requests.len(), requests[0].body().as_ref()),
            (1, br#"{"resource_id":"a","sort":["\"_id\" asc"]}"#.as_slice())
        );
    }
}

#[test]
fn the_size_and_the_fields_of_a_table_are_shown() {
    for (name, table) in [("datastore_info", None), ("datastore_info.alias", Some("seeded_readings"))] {
        for exchange in exchanges(name) {
            let table = table.unwrap_or_else(|| sent(&exchange, "/body/id"));
            let info = replayed(&DatastoreInfo::builder(table).build(), &exchange);
            assert_whole_but_for_nulls(&info, &with_one_name_for_each_type(exchange.response.success()));
            let meta = info.meta.unwrap();
            assert_eq!((meta.count, meta.table_type), (Some(4), Some(TableType::Table)));
            assert_eq!(meta.aliases[0].as_str(), "seeded_readings");
            assert_eq!((info.fields[0].id.as_str(), &info.fields[4].field_type), ("station", &FieldType::Json));
            assert!(info.fields[0].schema.as_ref().unwrap().is_index);
        }
    }
    for exchange in exchanges("datastore_info.fields-only")
        .into_iter()
        .filter(|exchange| exchange.release == "2.12")
    {
        let info = DatastoreInfo::builder(sent(&exchange, "/body/id")).without_meta().without_fields_schema();
        let info = replayed(&info.build(), &exchange);
        assert_eq!((info.meta, info.fields[0].schema.clone()), (None, None));
    }
}

#[test]
fn leaving_something_out_of_the_description_of_a_table_needs_2_12() {
    let argument = |name: &str| Some(CallPart::Argument(ArgumentName::from(name)));
    let cases = [
        (DatastoreInfo::builder("a").without_meta().build(), argument("include_meta")),
        (DatastoreInfo::builder("a").without_fields_schema().build(), argument("include_fields_schema")),
        (DatastoreInfo::builder("a").include_meta().include_fields_schema().build(), None),
    ];
    for (info, needed) in cases {
        for release in supported() {
            assert_eq!(unsupported(profile(&release), &info), needed.clone().filter(|_| release.name != "2.12"));
        }
        assert_eq!(unsupported(SiteProfile::unknown(), &info), needed);
    }
}

#[test]
fn an_sql_query_returns_its_records() {
    for exchange in exchanges("datastore_search_sql") {
        let found = replayed(&DatastoreSearchSql::builder(sent(&exchange, "/body/sql")).build(), &exchange);
        assert_eq!(stations(&found.records), ["North", "South"]);
        assert!(!found.records_truncated);
        assert_eq!(found.fields[1].field_type, FieldType::Integer);
    }
    for exchange in exchanges("datastore_search_sql.two-statements") {
        let search = DatastoreSearchSql::builder("SELECT 1; SELECT 2").build();
        assert_request(&search, &exchange);
        assert!(matches!(read(&search, &exchange), Err(ResponseError::Action { .. })));
    }
}

#[test]
fn equal_records_are_left_out_after_the_page_was_cut_before_2_12() {
    let found = exchanges("datastore_search.distinct").into_iter().map(|exchange| {
        let search = DatastoreSearch::builder(table(&exchange)).distinct().fields(["station"]);
        let search = search.sort([Order::ascending("station")]).limit(2);
        replayed(&search.build(), &exchange).records.len()
    });
    assert_eq!(found.collect::<Vec<_>>(), [1, 1, 2]);
}
