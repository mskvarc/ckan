//! Operations that write a table.

use crate::{
    operations::profile,
    recorded::Exchange,
    release::supported,
    replay::{assert_request, assert_whole_but_for_nulls, exchanges, read, replayed, sent},
};
use ckan::{
    http::{
        ActionErrorKind,
        ApiEndpoint,
        RequestError,
        ResponseError,
        SiteProfile,
        Unsupported,
        operation::{
            ArgumentName,
            CallPart,
            DatastoreCreate,
            DatastoreCreateWithResource,
            DatastoreDelete,
            DatastoreDropTable,
            DatastoreFunctionCreate,
            DatastoreFunctionDelete,
            DatastoreRecordsDelete,
            DatastoreRecordsDeleteAll,
            DatastoreRunTriggers,
            DatastoreSearch,
            DatastoreUpsert,
            Operation,
            ResourceShow,
        },
    },
    model::{ArgumentMode, FieldDraft, FieldInfo, FieldType, FunctionArgument, Record, RecordCount, TableResourceDraft, UpsertMethod},
    query::filter::{Filter, field},
};
use serde_json::{Value, json};

/// The table a recorded call is about.
fn table(exchange: &Exchange) -> &str {
    sent(exchange, "/body/resource_id")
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

/// Checks that a call only goes to sites from `release` on. It also goes to a site of unknown release, but only if
/// `is_refused` says that an older site would refuse it.
fn assert_needs<O: Operation>(operation: &O, release: &str, part: &CallPart, is_refused: bool) {
    let mut is_new = false;
    for supported in supported() {
        is_new |= supported.name == release;
        let expected = (!is_new).then(|| part.clone());
        assert_eq!(unsupported(profile(&supported), operation), expected, "{}", supported.name);
    }
    let expected = (!is_refused).then(|| part.clone());
    assert_eq!(unsupported(SiteProfile::unknown(), operation), expected);
}

fn argument(name: &str) -> CallPart {
    CallPart::Argument(ArgumentName::from(name))
}

/// The body of a request to a site whose release isn't known.
fn body<O: Operation>(operation: &O) -> Value {
    let endpoint = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap()).build().unwrap();
    serde_json::from_slice(endpoint.request(operation).unwrap().body()).unwrap()
}

fn record(station: &str, count: i32) -> Record {
    Record::default().with("station", station).with("count", count)
}

/// The four records of every recorded table.
fn four() -> [Record; 4] {
    [("North", 1), ("South", 2), ("East", 3), ("West", 4)].map(|(station, count)| record(station, count))
}

/// The two fields of every recorded table.
fn fields() -> [FieldDraft; 2] {
    [("station", FieldType::Text), ("count", FieldType::Integer)].map(FieldDraft::from)
}

#[test]
fn a_table_is_created_together_with_its_resource() {
    for exchange in exchanges("datastore_create") {
        let resource = TableResourceDraft::builder(sent(&exchange, "/body/resource/package_id"))
            .name("created")
            .build();
        let info = FieldInfo::builder().label("Station").notes("Its name").build();
        let station = FieldDraft::builder("station").field_type(FieldType::Text).info(info).build().unwrap();
        let [_, count] = fields();
        let create = DatastoreCreateWithResource::builder(&resource)
            .aliases([sent(&exchange, "/body/aliases/0")])
            .fields([station, count])
            .records(four())
            .primary_key(["station"])
            .indexes(["count"])
            .calculate_record_count(RecordCount::Now)
            .build();
        let created = replayed(&create, &exchange);
        assert_whole_but_for_nulls(&created, exchange.response.success());
        assert_eq!(created.aliases.unwrap()[0].as_str(), "recorded_alias");
        assert_eq!(created.primary_key.unwrap()[0].as_str(), "station");
        assert_eq!(created.indexes.unwrap()[0][0].as_str(), "count");
        assert_eq!(created.fields.unwrap()[1].field_type, Some(FieldType::Integer));
        assert_eq!(created.records, None);
    }
    for exchange in exchanges("datastore_create.triggers") {
        let resource = TableResourceDraft::builder(sent(&exchange, "/body/resource/package_id"))
            .name("triggered")
            .build();
        let create = DatastoreCreateWithResource::builder(&resource)
            .fields(fields())
            .records(four())
            .triggers(["recorded_trigger"]);
        let created = replayed(&create.build(), &exchange);
        assert_whole_but_for_nulls(&created, exchange.response.success());
        assert_eq!(created.triggers.unwrap()[0].function.as_str(), "recorded_trigger");
    }
}

#[test]
fn a_table_that_is_there_is_changed() {
    let added = || FieldDraft::from(("added", FieldType::Boolean));
    for exchange in exchanges("datastore_create.add-field") {
        let [station, count] = fields();
        let create = DatastoreCreate::builder(table(&exchange)).fields([station, count, added()]).force().build();
        assert_whole_but_for_nulls(&replayed(&create, &exchange), exchange.response.success());
        assert_eq!(unsupported(SiteProfile::unknown(), &create), None);
    }
    for exchange in exchanges("datastore_create.include-records") {
        let create = DatastoreCreate::builder(table(&exchange))
            .records([record("Centre", 5)])
            .force()
            .include_records()
            .build();
        assert_needs(&create, "2.12", &argument("include_records"), false);
        if exchange.release == "2.12" {
            let created = replayed(&create, &exchange);
            assert_whole_but_for_nulls(&created, exchange.response.success());
            assert_eq!(created.records.unwrap()[0].get("_id").unwrap().to_string(), "5");
        }
    }
    for exchange in exchanges("datastore_create.delete-fields") {
        let create = DatastoreCreate::builder(table(&exchange)).fields(fields()).delete_fields().force().build();
        assert_needs(&create, "2.11", &argument("delete_fields"), false);
        if exchange.release != "2.10" {
            assert_whole_but_for_nulls(&replayed(&create, &exchange), exchange.response.success());
        }
    }
}

#[test]
fn records_are_written_and_returned_as_the_release_does_it() {
    let two = || [record("North", 10), record("Coast", 6)];
    for exchange in exchanges("datastore_upsert") {
        let upsert = DatastoreUpsert::builder(table(&exchange), two())
            .method(UpsertMethod::Upsert)
            .calculate_record_count(RecordCount::Now);
        let written = replayed(&upsert.build(), &exchange);
        assert_whole_but_for_nulls(&written, exchange.response.success());
        assert_eq!(written.method, Some(UpsertMethod::Upsert));
        assert_eq!(written.records, (exchange.release != "2.12").then(|| two().to_vec()));
    }
    for exchange in exchanges("datastore_upsert.include-records") {
        let upsert = DatastoreUpsert::builder(table(&exchange), two()).include_records().build();
        assert_needs(&upsert, "2.12", &argument("include_records"), false);
        if exchange.release == "2.12" {
            let written = replayed(&upsert, &exchange);
            assert_whole_but_for_nulls(&written, exchange.response.success());
            assert_eq!(written.records.unwrap()[1].get("_id").unwrap().to_string(), "7");
        }
    }
    for exchange in exchanges("datastore_upsert.dry-run") {
        let upsert = DatastoreUpsert::builder(table(&exchange), [record("Dry", 7)])
            .method(UpsertMethod::Insert)
            .dry_run();
        assert_whole_but_for_nulls(&replayed(&upsert.build(), &exchange), exchange.response.success());
    }
    for exchange in exchanges("datastore_upsert.wrong-type") {
        let record = Record::default().with("station", "x").with("count", "many");
        let upsert = DatastoreUpsert::builder(table(&exchange), [record]).build();
        assert_request(&upsert, &exchange);
        let Err(ResponseError::Action { error, .. }) = read(&upsert, &exchange) else {
            panic!("{} takes a text for a number", exchange.release);
        };
        assert!(matches!(error.kind, ActionErrorKind::Validation(_)));
    }
}

#[test]
fn a_count_in_the_background_is_not_asked_of_a_site_that_takes_it_for_none() {
    let part = argument("calculate_record_count");
    let filter = || field("a").is(1);
    let none: [Record; 0] = [];
    let background = RecordCount::Background;
    for exchange in exchanges("datastore_upsert.background-count") {
        let upsert = DatastoreUpsert::builder(table(&exchange), none.clone())
            .calculate_record_count(background)
            .build();
        assert_needs(&upsert, "2.12", &part, false);
        if exchange.release == "2.12" {
            assert_whole_but_for_nulls(&replayed(&upsert, &exchange), exchange.response.success());
        }
    }
    let resource = TableResourceDraft::builder("a").build();
    let with_resource = DatastoreCreateWithResource::builder(&resource).calculate_record_count(background);
    assert_needs(&with_resource.build(), "2.12", &part, false);
    let create = DatastoreCreate::builder("a").calculate_record_count(background).build();
    assert_needs(&create, "2.12", &part, false);
    let delete = DatastoreDelete::builder("a", filter()).calculate_record_count(background).build();
    assert_needs(&delete, "2.12", &part, false);
    // 2.10 doesn't have these two actions, and an error names only the first thing that a site lacks.
    for release in supported().into_iter().filter(|release| release.name != "2.10") {
        let needed = (release.name == "2.11").then(|| part.clone());
        let delete = DatastoreRecordsDelete::builder("a", filter()).calculate_record_count(background).build();
        assert_eq!(unsupported(profile(&release), &delete), needed);
        let delete = DatastoreRecordsDeleteAll::builder("a").calculate_record_count(background).build();
        assert_eq!(unsupported(profile(&release), &delete), needed);
    }
    for count in [RecordCount::Skip, RecordCount::Now] {
        let create = DatastoreCreate::builder("a").calculate_record_count(count).build();
        assert_eq!(unsupported(SiteProfile::unknown(), &create), None);
    }
}

#[test]
fn records_are_deleted_by_a_filter() {
    let station = |name: &str| field("station").is(name);
    for exchange in exchanges("datastore_delete.filters") {
        let deleted = replayed(&DatastoreDelete::builder(table(&exchange), station("North")).build(), &exchange);
        assert_whole_but_for_nulls(&deleted, exchange.response.success());
        assert_eq!(
            (deleted.filters.unwrap().to_string(), deleted.deleted_records),
            (r#"{"station":"North"}"#.to_owned(), None)
        );
    }
    for exchange in exchanges("datastore_records_delete") {
        let delete = DatastoreRecordsDelete::builder(table(&exchange), station("North")).calculate_record_count(RecordCount::Now);
        assert_whole_but_for_nulls(&replayed(&delete.build(), &exchange), exchange.response.success());
    }
    for exchange in exchanges("datastore_delete.include-deleted-records") {
        let delete = DatastoreDelete::builder(table(&exchange), station("South")).include_deleted_records().build();
        assert_needs(&delete, "2.12", &argument("include_deleted_records"), true);
        if exchange.release == "2.12" {
            let deleted = replayed(&delete, &exchange);
            assert_eq!(deleted.deleted_records.unwrap()[0].get("count").unwrap().to_string(), "2");
        }
    }
    for exchange in exchanges("datastore_records_delete.include-deleted-records") {
        let delete = DatastoreRecordsDelete::builder(table(&exchange), station("South"))
            .include_deleted_records()
            .build();
        if exchange.release == "2.12" {
            assert_eq!(replayed(&delete, &exchange).deleted_records.unwrap().len(), 1);
        } else {
            let site = supported().into_iter().find(|release| release.name == exchange.release).unwrap();
            assert_eq!(unsupported(profile(&site), &delete), Some(argument("include_deleted_records")));
        }
        // Unlike with `datastore_delete`, 2.11 doesn't refuse the argument here.
        assert_eq!(unsupported(SiteProfile::unknown(), &delete), Some(argument("include_deleted_records")));
    }
}

#[test]
fn a_range_of_records_is_deleted_only_from_2_12_on() {
    let above = || field("count").gt(3);
    for exchange in exchanges("datastore_delete.range") {
        let delete = DatastoreDelete::builder(table(&exchange), above()).build();
        assert_needs(&delete, "2.12", &argument("filters"), false);
        if exchange.release == "2.12" {
            assert_whole_but_for_nulls(&replayed(&delete, &exchange), exchange.response.success());
        }
    }
    for exchange in exchanges("datastore_records_delete.range") {
        let delete = DatastoreRecordsDelete::builder(table(&exchange), above()).build();
        assert_eq!(unsupported(SiteProfile::unknown(), &delete), Some(argument("filters")));
        if exchange.release == "2.12" {
            assert_whole_but_for_nulls(&replayed(&delete, &exchange), exchange.response.success());
        }
    }
    let either = DatastoreDelete::builder("a", above() | field("count").is(0)).build();
    assert_needs(&either, "2.12", &argument("filters"), true);
}

#[test]
fn a_deletion_spells_a_name_that_starts_with_a_dollar_as_the_site_reads_it() {
    let filter = || field("$price").is(1);
    for release in supported() {
        let endpoint = ApiEndpoint::builder()
            .base_url("https://data.example.org".parse().unwrap())
            .profile(profile(&release));
        let endpoint = endpoint.build().unwrap();
        let name = if release.name == "2.12" { "$$price" } else { "$price" };
        let expected = json!({ "resource_id": "a", "filters": { name: 1 } });
        let mut requests = vec![endpoint.request(&DatastoreDelete::builder("a", filter()).build()).unwrap()];
        if release.name != "2.10" {
            requests.push(endpoint.request(&DatastoreRecordsDelete::builder("a", filter()).build()).unwrap());
        }
        for request in requests {
            assert_eq!(serde_json::from_slice::<Value>(request.body()).unwrap(), expected, "{}", release.name);
        }
    }
}

/// Every way to make a filter from nothing.
fn filters_from_nothing() -> Vec<Filter> {
    let none: [&str; 0] = [];
    let nothing = || field("station").any_of(none);
    vec![
        nothing(),
        Filter::any_of([]),
        Filter::any_of([nothing()]),
        nothing() | nothing(),
        nothing() & field("station").is("North"),
        field("station").is("North") & Filter::any_of([]),
    ]
}

#[test]
fn a_filter_from_nothing_deletes_nothing_and_drops_no_table() {
    for exchange in exchanges("datastore_delete.no-record") {
        for filter in filters_from_nothing() {
            assert_whole_but_for_nulls(
                &replayed(&DatastoreDelete::builder(table(&exchange), filter).build(), &exchange),
                exchange.response.success(),
            );
        }
    }
    for exchange in exchanges("datastore_search.after-delete-of-no-record") {
        assert_eq!(replayed(&DatastoreSearch::builder(table(&exchange)).build(), &exchange).records.len(), 4);
    }
    for filter in filters_from_nothing() {
        let sent = body(&DatastoreDelete::builder("a", filter.clone()).build());
        assert_eq!(sent, json!({ "resource_id": "a", "filters": { "_id": null } }));
        let sent = body(&DatastoreRecordsDelete::builder("a", filter).build());
        assert_eq!(sent, json!({ "resource_id": "a", "filters": { "_id": null } }));
    }
}

#[test]
fn no_deletion_of_records_is_sent_without_a_condition() {
    let filters = filters_from_nothing().into_iter().chain([
        field("a").is(""),
        field("a").any_of([""]),
        field("$or").is(1),
        field("").is(1),
        field("a").is(1) | field("b").lt(2),
        (field("a").is(1) | field("b").is(2)) & (field("c").is(1) | field("d").is(2)),
    ]);
    for filter in filters {
        for sent in [
            body(&DatastoreDelete::builder("a", filter.clone()).force().build()),
            body(&DatastoreRecordsDelete::builder("a", filter).force().build()),
        ] {
            let conditions = sent["filters"].as_object().unwrap();
            assert!(!conditions.is_empty(), "{sent}");
            for list in conditions
                .iter()
                .filter(|(name, _)| ["$or", "$and"].contains(&name.as_str()))
                .map(|(_, list)| list)
            {
                assert!(list.as_array().unwrap().len() > 1 || conditions.len() > 1, "{sent}");
                assert!(list.as_array().unwrap().iter().all(|part| !part.as_object().unwrap().is_empty()), "{sent}");
            }
        }
    }
}

#[test]
fn a_table_is_dropped_or_emptied_only_by_the_call_of_that_name() {
    for exchange in exchanges("datastore_delete") {
        replayed(&DatastoreDropTable::builder(table(&exchange)).build(), &exchange);
    }
    assert_eq!(
        body(&DatastoreDropTable::builder("a").force().build()),
        json!({ "resource_id": "a", "force": true })
    );
    for exchange in exchanges("datastore_records_delete.every-record") {
        replayed(&DatastoreRecordsDeleteAll::builder(table(&exchange)).build(), &exchange);
    }
    assert_needs(&DatastoreRecordsDeleteAll::builder("a").build(), "2.11", &CallPart::Action, true);
    // `datastore_delete` can do the same, but 2.10 then takes the resource for one without a table.
    let active = exchanges("resource_show.after-empty-filter");
    let active = active.iter().map(|exchange| {
        let resource = replayed(&ResourceShow::builder(sent(exchange, "/body/id")).build(), exchange);
        resource.datastore_active
    });
    assert_eq!(active.collect::<Vec<_>>(), [Some(false), Some(true), Some(true)]);
}

#[test]
fn a_function_is_created_and_deleted() {
    for exchange in exchanges("datastore_function_create") {
        let create = DatastoreFunctionCreate::builder("recorded_trigger", "BEGIN NEW.count := NEW.count + 1; RETURN NEW; END;")
            .rettype("trigger")
            .or_replace();
        replayed(&create.build(), &exchange);
    }
    for exchange in exchanges("datastore_function_create.argmode") {
        let doubled = FunctionArgument::new("doubled", "int4").with_mode(ArgumentMode::Out);
        let create = DatastoreFunctionCreate::builder("recorded_function", "BEGIN doubled := given * 2; END;")
            .arguments([FunctionArgument::new("given", "int4"), doubled])
            .rettype("int4")
            .build();
        assert_needs(&create, "2.12", &argument("arguments"), false);
        if exchange.release == "2.12" {
            replayed(&create, &exchange);
        }
    }
    let changed = [FunctionArgument::new("changed", "int4").with_mode(ArgumentMode::InOut)];
    let create = DatastoreFunctionCreate::builder("a", "BEGIN END;").arguments(changed).build();
    assert_needs(&create, "2.12", &argument("arguments"), false);
    let given = [FunctionArgument::new("given", "int4")];
    let create = DatastoreFunctionCreate::builder("a", "BEGIN END;").arguments(given).build();
    assert_eq!(unsupported(SiteProfile::unknown(), &create), None);
    for exchange in exchanges("datastore_function_delete") {
        replayed(&DatastoreFunctionDelete::builder("recorded_function").if_exists().build(), &exchange);
    }
    for exchange in exchanges("datastore_run_triggers") {
        assert_eq!(replayed(&DatastoreRunTriggers::builder(table(&exchange)).build(), &exchange), 4);
    }
}
