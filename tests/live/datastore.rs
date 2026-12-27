//! Writing and dumping tables, on every test site.

use crate::{
    site::{admin, sites, unused_name},
    tables::{Tables, ids, station},
};
use ckan::{
    client::ClientError,
    http::{
        ActionErrorKind,
        ResponseError,
        Unsupported,
        download::{DatastoreDump, DumpFormat},
    },
    model::{ArgumentMode, FieldDraft, FieldInfo, FieldType, FunctionArgument, Record, RecordCount, RecordId, ResourceDraft, UpsertMethod},
    query::{
        filter::{Filter, field},
        sort::Order,
    },
};
use serde_json::Value;

/// The names of the four stations a test's table starts with. Their counts are 1 to 4.
const STATIONS: [&str; 4] = ["North", "South", "East", "West"];

/// Whether the site knows that the resource has a table.
async fn has_table(tables: &Tables, table: &RecordId) -> bool {
    let resource = tables.client.resources().show(table).send().await.unwrap();
    resource.datastore_active == Some(true)
}

/// A field of the table, with the label the test describes it by.
fn described(name: &str, field_type: FieldType, label: &str) -> FieldDraft {
    let info = FieldInfo::builder().label(label).build();
    FieldDraft::builder(name).field_type(field_type).info(info).build().unwrap()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_table_is_created_described_and_changed() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let alias = unused_name("alias");
        let created = datastore
            .create_with_resource(&tables.resource("described"))
            .fields([
                described("station", FieldType::Text, "Station"),
                described("count", FieldType::Integer, "Count"),
            ])
            .records([station("North", 1)])
            .primary_key(["station"])
            .indexes(["count"])
            .aliases([&*alias])
            .send()
            .await
            .unwrap();
        let table = created.resource_id;
        let info = datastore.info(&*alias).send().await.unwrap();
        let labels: Vec<_> = info.fields.iter().map(|field| field.info.as_ref().unwrap().label.clone().unwrap()).collect();
        assert_eq!(labels, ["Station", "Count"]);
        // The key is an index, not a constraint of the database.
        let schemas: Vec<_> = info.fields.iter().map(|field| field.schema.as_ref().unwrap()).collect();
        assert_eq!((schemas[0].uniquekey, schemas[0].is_index, schemas[1].is_index), (false, true, true));

        // What a call doesn't name stays, and a new field gets a type of its own.
        let fields = [("station", FieldType::Text), ("count", FieldType::Integer), ("open", FieldType::Boolean)];
        datastore.create(&table).fields(fields).send().await.unwrap();
        let info = datastore.info(&table).send().await.unwrap();
        assert_eq!((info.fields.len(), &info.fields[2].field_type), (3, &FieldType::Boolean));
        assert_eq!(info.fields[0].info.as_ref().unwrap().label.as_deref(), Some("Station"));
        assert_eq!(info.meta.unwrap().aliases[0].as_str(), alias);

        // An empty list removes whatever it stands for.
        let none: [&str; 0] = [];
        datastore.create(&table).aliases(none).indexes(none).send().await.unwrap();
        let info = datastore.info(&table).send().await.unwrap();
        assert_eq!(
            (info.meta.unwrap().aliases, info.fields[1].schema.as_ref().unwrap().is_index),
            (Vec::new(), false)
        );
        assert_eq!(datastore.search(&*alias).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));

        let fewer = datastore.create(&table).fields([("station", FieldType::Text)]).delete_fields().send().await;
        if site.release.name == "2.10" {
            assert!(matches!(fewer, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        } else {
            fewer.unwrap();
            let left = datastore.info(&table).send().await.unwrap().fields;
            assert_eq!(left.iter().map(|field| field.id.as_str()).collect::<Vec<_>>(), ["station"]);
        }
        assert_eq!(tables.ids(&table).await, [1]);
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn records_are_inserted_updated_and_upserted() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let table = tables.stations(&STATIONS[..2]).await;
        let counts = async || -> Vec<String> {
            let found = datastore.search(&table).sort([Order::ascending("station")]).send().await.unwrap();
            found.records.iter().map(|record| record.get("count").unwrap().to_string()).collect()
        };
        let write = |method: UpsertMethod, record: Record| datastore.upsert(&table, [record]).method(method).send();
        let is_refused = |result: Result<_, ClientError<_>>| matches!(result.unwrap_err().kind(), Some(ActionErrorKind::Validation(_)));

        write(UpsertMethod::Insert, station("East", 3)).await.unwrap();
        assert!(is_refused(write(UpsertMethod::Insert, station("East", 4)).await), "the key is there");
        write(UpsertMethod::Update, station("East", 5)).await.unwrap();
        assert!(is_refused(write(UpsertMethod::Update, station("Coast", 6)).await), "the key is not there");
        write(UpsertMethod::Upsert, station("Coast", 6)).await.unwrap();
        write(UpsertMethod::Upsert, station("Coast", 7)).await.unwrap();
        assert_eq!(counts().await, ["7", "5", "1", "2"]);
        datastore.upsert(&table, [station("Dry", 8)]).dry_run().send().await.unwrap();
        assert_eq!(counts().await.len(), 4);

        // If one record is refused, the others don't get in either.
        let wrong = Record::default().with("station", "Wrong").with("count", "many");
        assert!(is_refused(datastore.upsert(&table, [station("Right", 9), wrong]).send().await));
        assert_eq!(counts().await.len(), 4);

        // You can also name a record by the number CKAN gave it.
        write(UpsertMethod::Update, Record::default().with("_id", 1).with("count", 10)).await.unwrap();
        assert_eq!(counts().await, ["7", "5", "10", "2"]);
        let nothing: [Record; 0] = [];
        datastore.upsert(&table, nothing).send().await.unwrap();

        let returned = datastore.upsert(&table, [station("Bay", 11)]).include_records().send().await;
        let counted = datastore.upsert(&table, [station("Cape", 12)]).calculate_record_count(RecordCount::Background);
        if site.release.name == "2.12" {
            let returned = returned.unwrap().records.unwrap();
            assert_eq!(returned[0].get("count").unwrap().to_string(), "11");
            assert!(returned[0].get("_id").is_some());
            counted.send().await.unwrap();
            assert_eq!(datastore.search(&table).limit(0).send().await.unwrap().total, Some(6));
        } else {
            assert!(matches!(returned, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
            assert!(matches!(counted.send().await, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
            assert_eq!(counts().await.len(), 4, "an older site gets no call that it would misread");
        }
        tables.purge().await;
    }
}

/// Every way to make a filter from nothing, which is what happens when a list turns out empty.
fn filters_from_nothing() -> Vec<Filter> {
    let none: [&str; 0] = [];
    let nothing = || field("station").any_of(none);
    vec![
        nothing(),
        Filter::any_of([]),
        nothing() | nothing(),
        nothing() & field("station").is("North"),
        field("count").is(1) & Filter::any_of([]),
    ]
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_filter_from_nothing_deletes_nothing_and_drops_no_table() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let table = tables.stations(&STATIONS).await;
        for filter in filters_from_nothing() {
            datastore.delete_records(&table, filter.clone()).send().await.unwrap();
            datastore.delete_records(&table, filter.clone()).force().send().await.unwrap();
            let by_records_delete = datastore.records_delete(&table, filter.clone()).force().send().await;
            assert_eq!(by_records_delete.is_ok(), site.release.name != "2.10");
            assert_eq!(tables.ids(&table).await, [1, 2, 3, 4], "{filter} on {}", site.release.name);
            assert!(has_table(&tables, &table).await);
        }
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_deletion_takes_exactly_the_records_that_a_search_finds() {
    let count = || field("count");
    let everywhere = [
        (field("station").is("North"), vec![1]),
        (count().any_of([2, 3]), vec![2, 3]),
        (count().any_of([1, 2]) & field("station").is("South"), vec![2]),
        (field("station").is("Coast"), vec![]),
        (count().any_of([1, 2, 3, 4]), vec![1, 2, 3, 4]),
        (field("$left").is(3), vec![2]),
    ];
    let later = [
        (count().gt(3), vec![4]),
        (count().gte(2) & count().lt(4), vec![2, 3]),
        (count().is(1) | field("station").is("West"), vec![1, 4]),
        ((count().lt(2) | count().gt(3)) & field("$left").gte(2), vec![1]),
        (count().is(1) & count().is(2), vec![]),
        (field("_id").lte(2), vec![1, 2]),
    ];
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let is_new = site.release.name == "2.12";
        let fields = [("station", FieldType::Text), ("count", FieldType::Integer), ("$left", FieldType::Integer)];
        let filters = everywhere
            .iter()
            .map(|filter| (true, filter))
            .chain(later.iter().map(|filter| (is_new, filter)));
        for (is_read, (filter, expected)) in filters {
            for by_records_delete in [false, true] {
                let records = (1..).zip(STATIONS).map(|(count, name)| station(name, count).with("$left", 5 - count));
                let table = tables.table(&fields, records).await;
                let deleted = if by_records_delete {
                    datastore.records_delete(&table, filter.clone()).send().await
                } else {
                    datastore.delete_records(&table, filter.clone()).send().await
                };
                let is_sent = is_read && !(by_records_delete && site.release.name == "2.10");
                if !is_sent {
                    assert!(matches!(deleted, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))), "{filter}");
                    continue;
                }
                deleted.unwrap_or_else(|error| panic!("{filter} on {}: {error:?}", site.release.name));
                let left: Vec<u64> = (1..=4).filter(|id| !expected.contains(id)).collect();
                assert_eq!(tables.ids(&table).await, left, "{filter} on {}", site.release.name);
                assert!(has_table(&tables, &table).await);
            }
        }
        if is_new {
            let table = tables.stations(&STATIONS).await;
            let deleted = datastore.delete_records(&table, count().gt(2)).include_deleted_records().send().await.unwrap();
            assert_eq!(ids(&deleted.deleted_records.unwrap()), [3, 4]);
        }
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn each_call_that_changes_a_table_leaves_a_number_of_records_that_is_right() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        for count in [RecordCount::Skip, RecordCount::Background] {
            let created = datastore
                .create_with_resource(&tables.resource("counted"))
                .fields([("station", FieldType::Text), ("count", FieldType::Integer)])
                .records((1..).zip(STATIONS).map(|(number, name)| station(name, number)))
                .calculate_record_count(count)
                .send()
                .await;
            // An older site wouldn't count at all.
            if count == RecordCount::Background && site.release.name != "2.12" {
                assert!(matches!(created, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
                continue;
            }
            let table = created.unwrap().resource_id;
            let total = async || datastore.search(&table).limit(0).send().await.unwrap().total;
            assert_eq!(total().await, Some(4));
            let add = datastore.create(&table).records([station("Coast", 5)]);
            add.calculate_record_count(count).send().await.unwrap();
            assert_eq!(total().await, Some(5));
            let delete = datastore.delete_records(&table, field("count").is(5));
            delete.calculate_record_count(count).send().await.unwrap();
            assert_eq!(total().await, Some(4));
            if site.release.name != "2.10" {
                let delete = datastore.records_delete(&table, field("count").is(1));
                delete.calculate_record_count(count).send().await.unwrap();
                assert_eq!(total().await, Some(3));
                datastore.records_delete_all(&table).calculate_record_count(count).send().await.unwrap();
                assert_eq!(total().await, Some(0));
            }
        }
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_records_that_a_call_adds_or_deletes_come_back_from_2_12_on() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let is_older = |error: ClientError<_>| matches!(error, ClientError::Unsupported(Unsupported::OlderRelease { .. }));
        let resource = tables.resource("returned");
        let created = datastore
            .create_with_resource(&resource)
            .fields([("station", FieldType::Text), ("count", FieldType::Integer)])
            .records([station("North", 1)])
            .include_records()
            .send()
            .await;
        let table = tables.stations(&STATIONS).await;
        let added = datastore.create(&table).records([station("Coast", 5)]).include_records().send().await;
        let filter = field("count").any_of([4, 5]);
        let deleted = datastore.records_delete(&table, filter).include_deleted_records().send().await;
        if site.release.name == "2.12" {
            assert_eq!(ids(&created.unwrap().records.unwrap()), [1]);
            assert_eq!(ids(&added.unwrap().records.unwrap()), [5]);
            assert_eq!(ids(&deleted.unwrap().deleted_records.unwrap()), [4, 5]);
        } else {
            assert!(is_older(created.unwrap_err()) && is_older(added.unwrap_err()) && is_older(deleted.unwrap_err()));
            assert_eq!(tables.ids(&table).await, [1, 2, 3, 4]);
        }
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_table_is_dropped_or_emptied_by_the_call_of_that_name() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let table = tables.stations(&STATIONS).await;
        let emptied = datastore.records_delete_all(&table).send().await;
        if site.release.name == "2.10" {
            assert!(matches!(emptied, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
            assert_eq!(tables.ids(&table).await, [1, 2, 3, 4]);
        } else {
            emptied.unwrap();
            assert!(has_table(&tables, &table).await);
            assert_eq!(datastore.info(&table).send().await.unwrap().fields.len(), 2);
            datastore.upsert(&table, [station("North", 1)]).send().await.unwrap();
            assert_eq!(tables.ids(&table).await, [5]);
        }
        datastore.drop_table(&table).send().await.unwrap();
        assert!(!has_table(&tables, &table).await);
        assert_eq!(datastore.search(&table).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
        assert_eq!(datastore.drop_table(&table).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_table_of_a_file_is_changed_only_by_force() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let draft = ResourceDraft::builder().name("linked").url("https://example.org/readings").build();
        let resource = tables.client.resources().create(tables.dataset(), &draft).send().await.unwrap().id;
        let is_refused = |result: Result<(), ClientError<_>>| matches!(result.unwrap_err().kind(), Some(ActionErrorKind::Validation(_)));
        let fields = [("station", FieldType::Text), ("count", FieldType::Integer)];
        assert!(is_refused(datastore.create(&resource).fields(fields.clone()).send().await.map(|_| ())));
        datastore
            .create(&resource)
            .fields(fields)
            .primary_key(["station"])
            .records([station("North", 1), station("South", 2)])
            .force()
            .send()
            .await
            .unwrap();
        let more = || datastore.upsert(&resource, [station("East", 3)]);
        assert!(is_refused(more().send().await.map(|_| ())));
        more().force().send().await.unwrap();
        let fewer = || datastore.delete_records(&resource, field("count").is(1));
        assert!(is_refused(fewer().send().await.map(|_| ())));
        fewer().force().send().await.unwrap();
        assert_eq!(tables.ids(&resource).await, [2, 3]);
        if site.release.name != "2.10" {
            assert!(is_refused(datastore.records_delete_all(&resource).send().await));
            datastore.records_delete_all(&resource).force().send().await.unwrap();
            assert_eq!(tables.ids(&resource).await, [0; 0]);
        }
        assert!(is_refused(datastore.drop_table(&resource).send().await));
        datastore.drop_table(&resource).force().send().await.unwrap();
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_function_changes_each_record_of_the_table_that_has_it_as_a_trigger() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let name = unused_name("trigger");
        let add = |step: u32| format!("BEGIN NEW.count := NEW.count + {step}; RETURN NEW; END;");
        datastore.function_create(&*name, add(10)).rettype("trigger").send().await.unwrap();
        let again = datastore.function_create(&*name, add(20)).rettype("trigger").send().await.unwrap_err();
        assert!(matches!(again.kind(), Some(ActionErrorKind::Validation(_))));
        datastore.function_create(&*name, add(20)).rettype("trigger").or_replace().send().await.unwrap();

        let table = tables.stations(&STATIONS[..1]).await;
        datastore.create(&table).triggers([&*name]).send().await.unwrap();
        datastore.upsert(&table, [station("South", 2)]).send().await.unwrap();
        let found = datastore.search(&table).send().await.unwrap().records;
        let counts: Vec<_> = found.iter().map(|record| record.get("count").unwrap().to_string()).collect();
        assert_eq!(counts, ["1", "22"]);
        assert!(datastore.function_delete(&*name).send().await.is_err(), "a table has it");
        let with_trigger = datastore
            .create_with_resource(&tables.resource("triggered"))
            .fields([("station", FieldType::Text), ("count", FieldType::Integer)])
            .triggers([&*name])
            .records([station("North", 1)])
            .send()
            .await
            .unwrap();
        let found = datastore.search(&with_trigger.resource_id).send().await.unwrap().records;
        assert_eq!(found[0].get("count").unwrap().to_string(), "21");

        let unused = unused_name("function");
        assert!(datastore.function_delete(&*unused).send().await.is_err());
        datastore.function_delete(&*unused).if_exists().send().await.unwrap();
        let out = FunctionArgument::new("doubled", "int4").with_mode(ArgumentMode::Out);
        let create = datastore
            .function_create(&*unused, "BEGIN doubled := 2; END;")
            .arguments([out])
            .rettype("int4")
            .send()
            .await;
        if site.release.name == "2.12" {
            create.unwrap();
        } else {
            assert!(matches!(create, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        }
        datastore.function_delete(&*unused).if_exists().send().await.unwrap();
        tables.purge().await;
    }
}

// This is the test's last call to its table, and the dataset stays: 2.12.2 leaves the table locked, so any call that
// changes or drops it never comes back.
#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_triggers_of_a_table_are_run_for_the_records_it_has() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let name = unused_name("late-trigger");
        let function = datastore.function_create(&*name, "BEGIN NEW.count := NEW.count + 10; RETURN NEW; END;");
        function.rettype("trigger").send().await.unwrap();
        let table = tables.stations(&STATIONS).await;
        datastore.create(&table).triggers([&*name]).send().await.unwrap();
        assert_eq!(datastore.run_triggers(&table).send().await.unwrap(), 4);
        let first = datastore.search(&table).limit(1).send().await.unwrap().records.remove(0);
        // 2.12.2 returns the number but changes nothing.
        let expected = if site.release.name == "2.12" { "1" } else { "11" };
        assert_eq!(first.get("count").unwrap().to_string(), expected);
    }
}

/// The records of a dump, each as a list of its values, the way the format writes them.
fn read(format: DumpFormat, file: &str) -> Vec<Vec<String>> {
    let lines = |separator: char| {
        let values = move |line: &str| line.split(separator).map(str::to_owned).collect();
        file.lines().skip(1).map(values).collect()
    };
    match format {
        DumpFormat::Csv => lines(','),
        DumpFormat::Tsv => lines('\t'),
        DumpFormat::Json => {
            let file: Value = serde_json::from_str(file).unwrap();
            let values = |record: &Value| record.as_array().unwrap().iter().map(ToString::to_string).collect();
            file["records"].as_array().unwrap().iter().map(values).collect()
        }
        DumpFormat::Xml => {
            let value = |row: &str, name: &str| {
                let (_, rest) = row.split_once(&format!("<{name}>")).unwrap();
                rest.split_once('<').unwrap().0.to_owned()
            };
            let rows = file.split("<row ").skip(1);
            rows.map(|row| {
                let (id, _) = row.strip_prefix("_id=\"").unwrap().split_once('"').unwrap();
                vec![id.to_owned(), value(row, "group"), value(row, "index")]
            })
            .collect()
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dump_streams_a_whole_table_in_every_format() {
    const RECORDS: u64 = 1050;
    let records: Vec<Record> = (1..=RECORDS)
        .map(|index| Record::default().with("group", index % 3).with("index", index))
        .collect();
    let expected: Vec<Vec<String>> = (1..=RECORDS)
        .map(|index| [index, index % 3, index].map(|value| value.to_string()).to_vec())
        .collect();
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let fields = [("group", FieldType::Integer), ("index", FieldType::Integer)];
        let table = tables.table(&fields, records.clone()).await;
        for format in [DumpFormat::Csv, DumpFormat::Tsv, DumpFormat::Json, DumpFormat::Xml] {
            let dump = DatastoreDump::builder(&table).format(format).build();
            let mut stream = tables.client.datastore().dump(dump).stream().await.unwrap();
            let (mut file, mut pieces) = (Vec::new(), 0);
            while let Some(piece) = stream.next().await {
                file.extend_from_slice(&piece.unwrap());
                pieces += 1;
            }
            assert!(pieces > 1, "{format} came in one piece from {}", site.release.name);
            let file = String::from_utf8(file).unwrap();
            assert_eq!(read(format, &file), expected, "{format} from {}", site.release.name);
        }
        let whole = tables.client.datastore().dump(&table).send().await.unwrap();
        assert!(whole.content.starts_with(b"_id,group,index\r\n1,1,1\n"));
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_dump_has_only_the_records_it_is_asked_for() {
    let records: Vec<Record> = (1..=1050)
        .map(|index| Record::default().with("$group", index % 3).with("index", index))
        .collect();
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let fields = [("$group", FieldType::Integer), ("index", FieldType::Integer)];
        let table = tables.table(&fields, records.clone()).await;
        let datastore = tables.client.datastore();
        let index = |filter: Filter| DatastoreDump::builder(&table).filters(filter).fields(["index"]);
        let text = async |dump: DatastoreDump| String::from_utf8(datastore.dump(dump).send().await.unwrap().content.to_vec()).unwrap();
        let numbers = |file: &str| -> Vec<u32> { file.lines().skip(1).map(|line| line.parse().unwrap()).collect() };

        // The field's name starts with `$`, and the site reads the records in several pages.
        let of_group = text(index(field("$group").is(1)).build()).await;
        assert_eq!(numbers(&of_group), (1..=1050).step_by(3).collect::<Vec<_>>());
        // 2.12.2 would forget a condition on the record number after the first page.
        let ones = text(index(field("_id").any_of((1..=450).collect::<Vec<u32>>())).build()).await;
        assert_eq!(numbers(&ones), (1..=450).collect::<Vec<_>>());
        assert_eq!(numbers(&text(index(Filter::any_of([])).build()).await), [0; 0]);

        let sorted = DatastoreDump::builder(&table)
            .fields(["index", "$group"])
            .sort([Order::descending("$group")])
            .offset(1)
            .limit(3)
            .bom()
            .build();
        assert_eq!(text(sorted).await, "\u{feff}index,$group\r\n5,2\n8,2\n11,2\n");

        let ranged = index(field("_id").gt(10) & field("_id").lte(460)).build();
        if site.release.name == "2.12" {
            assert_eq!(numbers(&text(ranged).await), (11..=460).collect::<Vec<_>>());
            let either = index(field("_id").lte(420) | field("index").gt(1040)).build();
            assert_eq!(numbers(&text(either).await).len(), 430);
        } else {
            let refused = datastore.dump(ranged).send().await;
            assert!(matches!(refused, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        }
        let Err(ClientError::Response(ResponseError::NoFile { response })) = datastore.dump("no-such-table").stream().await else {
            panic!("{} dumps a table that is not there", site.release.name);
        };
        assert_eq!(response.status(), 404);
        tables.purge().await;
    }
}
