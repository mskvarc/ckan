//! Reading tables, on every test site.

use crate::{
    site::{AnyAction, admin, sites},
    tables::{Tables, ids, station},
};
use ckan::{
    client::ClientError,
    http::{ActionErrorKind, SiteProfile, Unsupported},
    model::{CsvRecords, Field, FieldName, FieldType, RawJson, Record, RecordId, TableAlias, TableType, TextSearch, TsvRecords},
    query::{
        filter::{Filter, SearchFilter, Value, field},
        sort::Order,
    },
};
use jiff::civil::date;
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeSet;

/// The records to compare filters with: a text, a number, a decimal, a yes or no, a time, a day, a list, and a field
/// whose name starts with `$`.
fn compared() -> ([(&'static str, FieldType); 8], [Record; 4]) {
    let fields = [
        ("text", FieldType::Text),
        ("number", FieldType::Integer),
        ("decimal", FieldType::Numeric),
        ("yes", FieldType::Boolean),
        ("time", FieldType::Timestamp),
        ("day", FieldType::Date),
        ("list", FieldType::TextArray),
        ("$price", FieldType::Float),
    ];
    let records = [
        r#"{"text":"a","number":1,"decimal":"0.1","yes":true,"time":"2025-01-01T12:00:00","day":"2025-01-01","list":["x","y"],"$price":0.5}"#,
        r#"{"text":"b","number":2,"decimal":"12345678901234567890.123456789","yes":false,"time":"2025-01-02T12:00:00.250000","day":"2025-02-01","list":["x"],"$price":1.5}"#,
        r#"{"text":"c \"d\", {e}","number":3,"decimal":"-7","yes":true,"time":"2025-01-03T12:00:00","day":"2025-03-01","list":["say \"hi\"","a,b\\"],"$price":2.5}"#,
        r#"{"text":"None"}"#,
    ];
    (fields, records.map(|record| serde_json::from_str(record).unwrap()))
}

/// Filters that every release understands, each with the numbers of the records it selects.
fn plain_filters() -> Vec<(Filter, Vec<u64>)> {
    let none: [&str; 0] = [];
    vec![
        (field("text").is("a"), vec![1]),
        (field("text").is(r#"c "d", {e}"#), vec![3]),
        (field("text").is("A"), vec![]),
        (field("text").any_of(["a", "b", "z"]), vec![1, 2]),
        (field("text").any_of(none), vec![]),
        (field("number").is(2), vec![2]),
        (field("number").is("2"), vec![2]),
        (field("number").any_of([1, 3]), vec![1, 3]),
        (field("decimal").is(0.1), vec![1]),
        (field("decimal").is("12345678901234567890.123456789"), vec![2]),
        (field("yes").is(true), vec![1, 3]),
        (field("time").is(date(2025, 1, 1).at(12, 0, 0, 0)), vec![1]),
        (field("time").is(date(2025, 1, 2).at(12, 0, 0, 250_000_000)), vec![2]),
        (field("day").is(date(2025, 2, 1)), vec![2]),
        (field("list").is(Value::array(["x", "y"])), vec![1]),
        (field("list").is(Value::array(["say \"hi\"", r"a,b\"])), vec![3]),
        (field("$price").is(1.5), vec![2]),
        (field("$price").any_of([0.5, 2.5]), vec![1, 3]),
        (field("_id").is(4), vec![4]),
        (field("yes").is(true) & field("number").is(3), vec![3]),
        (field("yes").is(false) & field("number").is(3), vec![]),
        (Filter::any_of([]), vec![]),
        (Filter::any_of([]) & field("number").is(1), vec![]),
        (Filter::any_of([]) | field("number").is(1), vec![1]),
    ]
}

/// Filters that need 2.12, each with the numbers of the records it selects.
fn later_filters() -> Vec<(Filter, Vec<u64>)> {
    let number = || field("number");
    vec![
        (number().gt(1), vec![2, 3]),
        (number().gte(1), vec![1, 2, 3]),
        (number().lt(3), vec![1, 2]),
        (number().lte(3), vec![1, 2, 3]),
        (number().gt(1) & number().lt(3), vec![2]),
        (number().gt(1) & number().gt(2), vec![3]),
        (number().is(1) & number().is(2), vec![]),
        (field("text").gt("a") & field("text").lt("c"), vec![2]),
        (field("time").gt(date(2025, 1, 2).at(12, 0, 0, 0)), vec![2, 3]),
        (field("day").lt(date(2025, 2, 1)), vec![1]),
        (field("$price").gte(1.5), vec![2, 3]),
        (field("$price").gt(0.5) & field("$price").lt(2.5), vec![2]),
        (number().is(1) | field("text").is("None"), vec![1, 4]),
        (Filter::any_of([number().is(1), number().is(2), number().gt(2)]), vec![1, 2, 3]),
        ((number().is(1) & field("yes").is(true)) | field("$price").is(1.5), vec![1, 2]),
        ((number().is(1) | number().is(2)) & field("yes").is(false), vec![2]),
        ((number().is(1) | number().is(2)) & (field("text").is("b") | field("text").is("c")), vec![2]),
        (
            (number().lt(3) & (field("yes").is(false) | field("$price").is(0.5))) | field("_id").is(4),
            vec![1, 2, 4],
        ),
        (number().any_of([1, 2]) & number().gt(1), vec![2]),
    ]
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn every_filter_selects_its_records() {
    let (fields, records) = compared();
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let table = tables.table(&fields, records.clone()).await;
        let search = async |filter: SearchFilter| tables.client.datastore().search(&table).filters(filter).send().await;
        for (filter, expected) in plain_filters() {
            let found = search(filter.clone().into()).await.unwrap_or_else(|error| panic!("{filter}: {error:?}"));
            assert_eq!(ids(&found.records), expected, "{filter} on {}", site.release.name);
        }
        for (filter, expected) in later_filters() {
            let found = search(filter.clone().into()).await;
            if site.release.name == "2.12" {
                let found = found.unwrap_or_else(|error| panic!("{filter}: {error:?}"));
                assert_eq!(ids(&found.records), expected, "{filter}");
            } else {
                assert!(matches!(found, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))), "{filter}");
            }
        }
        // A list at the top level: a record only has to match one of the filters.
        let several = [field("number").is(1), field("$price").gt(2) & field("yes").is(true)];
        let found = search(several.into()).await;
        if site.release.name == "2.12" {
            assert_eq!(ids(&found.unwrap().records), [1, 3]);
        } else {
            assert!(found.is_err());
        }
        assert_eq!(ids(&search([].into()).await.unwrap().records), [0; 0]);
        assert_eq!(ids(&search([field("number").is(2)].into()).await.unwrap().records), [2]);
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_older_site_refuses_what_it_is_asked_when_its_release_is_not_known() {
    let (fields, records) = compared();
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let table = tables.table(&fields, records.clone()).await;
        let unknown = tables.client.with_profile(SiteProfile::unknown());
        let search = async |filter: Filter| unknown.datastore().search(&table).filters(filter).send().await;
        let is_new = site.release.name == "2.12";
        // Each is spelled for 2.12, and an older site says it has no such field.
        for (filter, expected) in [
            (field("$price").is(1.5), [2].as_slice()),
            (field("number").is(1) | field("number").is(2), &[1, 2]),
        ] {
            match search(filter).await {
                Ok(found) => assert_eq!((is_new, ids(&found.records).as_slice()), (true, expected)),
                Err(error) => assert!(!is_new && matches!(error.kind(), Some(ActionErrorKind::Validation(_))), "{error:?}"),
            }
        }
        // An older site fails on a range or finds nothing, so the client doesn't ask.
        let ranged = search(field("number").gt(1)).await;
        assert!(matches!(ranged, Err(ClientError::Unsupported(Unsupported::UnknownRelease { .. }))));
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_pages_of_a_table_have_every_record_once() {
    // More than the 400 records the test sites return at once, and not a multiple of it.
    const RECORDS: u64 = 1050;
    let records = (0..RECORDS).map(|index| Record::default().with("group", index % 3).with("index", index));
    let records: Vec<Record> = records.collect();
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let fields = [("group", FieldType::Integer), ("index", FieldType::Integer)];
        let table = tables.table(&fields, records.clone()).await;
        let datastore = tables.client.datastore();
        let all: Vec<u64> = (1..=RECORDS).collect();

        let mut pages = datastore.search(&table).limit(10_000).pages();
        let (mut sizes, mut totals, mut starts, mut found) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        while let Some(page) = pages.next().await {
            let page = page.unwrap();
            sizes.push(page.records.len());
            totals.push(page.total);
            starts.push(page.next_page.is_some());
            found.extend(ids(&page.records));
        }
        assert_eq!((sizes, totals), (vec![400, 400, 250], vec![Some(RECORDS), None, None]));
        assert_eq!(starts, [site.release.name == "2.12"; 3], "{}", site.release.name);
        assert_eq!(found, all);

        // A page as long as the limit may be the last one, so the client asks for another.
        assert_eq!(ids(&datastore.search(&table).limit(350).pages().try_collect().await.unwrap()), all);
        let lists = datastore.search_lists(&table).fields(["_id"]).limit(500).pages().try_collect().await.unwrap();
        assert_eq!(lists.len(), 1050);
        assert_eq!(lists.into_iter().map(|record| record[0].to_string()).collect::<BTreeSet<_>>().len(), 1050);

        // Records that tie in the sorted field are each on one page only, whatever we ask for.
        let sorted = datastore.search(&table).sort([Order::descending("group")]).limit(100).pages();
        let sorted = ids(&sorted.try_collect().await.unwrap());
        assert_eq!(sorted[..2], [3, 6]);
        assert_eq!(sorted.iter().copied().collect::<BTreeSet<_>>().len(), 1050);
        let of_group = datastore.search(&table).filters(field("group").is(1)).limit(100).offset(5).pages();
        let expected: Vec<u64> = all.iter().copied().filter(|id| id % 3 == 2).skip(5).collect();
        assert_eq!(ids(&of_group.try_collect().await.unwrap()), expected);
        let words = datastore.search(&table).q("7").limit(1).pages().try_collect().await.unwrap();
        assert_eq!(ids(&words), [8]);
        assert_eq!(datastore.search(&table).limit(0).pages().try_collect().await.unwrap(), []);
        if site.release.name == "2.12" {
            // Our condition on the record number and the start of each page apply together.
            let some = datastore.search(&table).filters(field("_id").gt(100) & field("_id").lte(900)).limit(150);
            let expected: Vec<u64> = (101..=900).collect();
            assert_eq!(ids(&some.pages().try_collect().await.unwrap()), expected);
        }
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_search_does_what_each_argument_says() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let table = tables.stations(&["East coast", "West coast", "North", "South"]).await;
        let datastore = tables.client.datastore();
        let names = |records: &[Record]| -> Vec<String> {
            #[derive(Deserialize)]
            struct Named {
                station: String,
            }
            records.iter().map(|record| record.read::<Named>().unwrap().station).collect()
        };
        let sorted = datastore.search(&table).sort([Order::descending("station").nulls_last()]).limit(2).offset(1);
        assert_eq!(names(&sorted.send().await.unwrap().records), ["South", "North"]);

        let words = datastore.search(&table).q("coast east").send().await.unwrap();
        assert_eq!(
            (names(&words.records), words.fields.last().unwrap().id.as_str()),
            (vec!["East coast".to_owned()], "rank")
        );
        let either = datastore.search(&table).q("nort:* | east").with_operators().sort([Order::ascending("_id")]);
        assert_eq!(names(&either.send().await.unwrap().records), ["East coast", "North"]);
        let in_field = datastore
            .search(&table)
            .q(TextSearch::in_fields([("station", "coast")]))
            .full_text("west")
            .language("simple");
        assert_eq!(names(&in_field.send().await.unwrap().records), ["West coast"]);

        let counted = datastore.search(&table).limit(1).send().await.unwrap();
        assert_eq!((counted.total, counted.limit), (Some(4), Some(1)));
        assert_eq!(datastore.search(&table).without_total().send().await.unwrap().total, None);

        let fields = datastore.search(&table).fields(["count"]).send().await.unwrap();
        assert_eq!(fields.fields.len(), 1);
        assert_eq!(fields.records[0], Record::default().with("count", 1));
        let none: [&str; 0] = [];
        assert_eq!(datastore.search(&table).fields(none).send().await.unwrap().records[0].iter().count(), 3);

        let more = [station("a", 7), station("b", 7), station("c", 8)];
        datastore.upsert(&table, more).send().await.unwrap();
        let distinct = datastore.search(&table).filters(field("count").any_of([7, 8])).distinct().fields(["count"]);
        assert_eq!(distinct.sort([Order::ascending("count")]).send().await.unwrap().records.len(), 2);

        let missing = datastore.search("no-such-table").send().await.unwrap_err();
        assert_eq!(missing.kind(), Some(&ActionErrorKind::NotFound));
        let refused = datastore.search(&table).fields(["no-such-field"]).send().await.unwrap_err();
        assert!(matches!(refused.kind(), Some(ActionErrorKind::Validation(_))));
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_record_keeps_every_digit_and_every_name_of_a_field() {
    const DIGITS: &str = "12345678901234567890.12345678901234567890";
    let long = "é".repeat(31);
    let names = [
        "$price",
        "$$price",
        "$or",
        "$serde_json::private::Number",
        "total",
        "records",
        "fields",
        "limit",
        "a,b",
        "a:b",
        "a b",
        "x desc",
        "it's",
        &long,
    ];
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let datastore = tables.client.datastore();
        let fields: Vec<_> = names.iter().map(|name| (*name, FieldType::Numeric)).collect();
        let record = |value: &str| names.iter().fold(Record::default(), |record, name| record.with(*name, value));
        let table = tables.table(&fields, [record(DIGITS), record("0.10")]).await;

        let found = datastore.search(&table).send().await.unwrap();
        let read: Vec<&FieldName> = found.fields.iter().map(|field| &field.id).collect();
        assert_eq!(read.iter().map(|name| name.as_str()).collect::<Vec<_>>(), [&["_id"], names.as_slice()].concat());
        for name in names {
            assert_eq!(found.records[0].get(name).unwrap().to_string(), DIGITS, "{name} on {}", site.release.name);
            assert_eq!(found.records[1].get(name).unwrap().to_string(), "0.10");
            let one = datastore
                .search(&table)
                .filters(field(name).is("0.1"))
                .fields([name])
                .sort([Order::descending(name)])
                .send()
                .await
                .unwrap();
            assert_eq!(
                (one.total, one.records),
                (Some(2 - 1), vec![Record::default().with(name, found.records[1].get(name).unwrap().clone())])
            );
        }
        let lists = datastore.search_lists(&table).fields(["$price"]).send().await.unwrap();
        assert_eq!(lists.records[0][0].to_string(), DIGITS);
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_table_is_returned_in_every_format() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let table = tables.stations(&["East, \"coast\"", "West"]).await;
        let datastore = tables.client.datastore();
        let csv = datastore.search_csv(&table).send().await.unwrap();
        assert_eq!((csv.records.as_str(), csv.total), ("1,\"East, \"\"coast\"\"\",1\n2,West,2\n", Some(2)));
        let tsv = datastore.search_tsv(&table).filters(field("station").is("West")).send().await.unwrap();
        assert_eq!((tsv.records.as_str(), tsv.fields.len()), ("2\tWest\t2\n", 3));
        let none: CsvRecords = datastore.search_csv(&table).offset(5).send().await.unwrap().records;
        assert!(none.is_empty());
        tables.purge().await;
    }
}

/// Checks that a search in another format takes every argument, by the first value of each record. `$search` makes the
/// call, and `$values` reads those values. The table has the stations of the test below.
macro_rules! assert_takes_every_argument {
    ($search:expr, $values:expr, $release:expr) => {
        let values = $values;
        let by_name = || $search.fields(["station"]).sort([Order::descending("station")]).limit(2).offset(1);
        assert_eq!(values(by_name().send().await.unwrap().records), ["South", "North"]);
        let filtered = $search.fields(["station"]).filters(field("count").is(2));
        assert_eq!(values(filtered.send().await.unwrap().records), ["West coast"]);
        let either = $search.fields(["station"]).q("nort:* | east").with_operators().sort([Order::ascending("_id")]);
        assert_eq!(values(either.send().await.unwrap().records), ["East coast", "North"]);
        let words = $search.fields(["station"]).q("west").language("simple");
        assert_eq!(values(words.send().await.unwrap().records), ["West coast"]);
        assert_eq!($search.without_total().send().await.unwrap().total, None);
        let paged = $search.limit(1).include_next_page().send().await;
        if $release == "2.12" {
            assert!(paged.unwrap().next_page.is_some());
        } else {
            assert!(matches!(paged, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        }
    };
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn ckan_returns_every_field_of_what_a_full_text_finds_and_names_only_those_it_is_asked_for() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let table = tables.stations(&["East coast", "West coast"]).await;
        for (format, records) in [
            ("csv", json!("2,West coast,2\n")),
            ("tsv", json!("2\tWest coast\t2\n")),
            ("lists", json!([[2, "West coast", 2]])),
        ] {
            let search = json!({ "resource_id": table, "full_text": "west", "fields": ["station"], "records_format": format });
            let found = tables.client.send(&AnyAction::new("datastore_search", search)).await.unwrap();
            assert_eq!(found["records"], records, "{format} from {}", site.release.name);
            assert_eq!(
                found["fields"],
                json!([{ "id": "station", "type": "text" }]),
                "{format} from {}",
                site.release.name
            );
        }
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn every_format_takes_every_argument_of_a_search() {
    let first_of_each_line = |file: &str, separator: char| -> Vec<String> {
        let first = |line: &str| line.split(separator).next().unwrap().to_owned();
        file.lines().map(first).collect()
    };
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let fields = [("station", FieldType::Text), ("count", FieldType::Integer)];
        let stations = [("East coast", 1), ("West coast", 2), ("North", 3), ("South", 3)];
        let table = tables.table(&fields, stations.map(|(name, count)| station(name, count))).await;
        let (datastore, release) = (tables.client.datastore(), site.release.name.as_str());
        let comma_separated = |records: CsvRecords| first_of_each_line(records.as_str(), ',');
        assert_takes_every_argument!(datastore.search_csv(&table), comma_separated, release);
        let tab_separated = |records: TsvRecords| first_of_each_line(records.as_str(), '\t');
        assert_takes_every_argument!(datastore.search_tsv(&table), tab_separated, release);
        let of_lists = |records: Vec<Vec<RawJson>>| -> Vec<String> {
            let first = |record: &Vec<RawJson>| record[0].to_string().trim_matches('"').to_owned();
            records.iter().map(first).collect()
        };
        assert_takes_every_argument!(datastore.search_lists(&table), of_lists, release);

        let names = |fields: &[Field]| -> Vec<String> { fields.iter().map(|field| field.id.to_string()).collect() };
        let csv = datastore.search_csv(&table).full_text("west").send().await.unwrap();
        assert_eq!(names(&csv.fields), ["_id", "station", "count", "rank"]);
        assert!(csv.records.as_str().starts_with("2,West coast,2,"));
        let tsv = datastore.search_tsv(&table).full_text("west").send().await.unwrap();
        assert_eq!(names(&tsv.fields), ["_id", "station", "count", "rank"]);
        assert!(tsv.records.as_str().starts_with("2\tWest coast\t2\t"));
        // CKAN adds a `rank` field, which it can't write into a list.
        let unnamed = datastore.search_lists(&table).q("west").send().await.unwrap_err();
        assert!(matches!(unnamed.kind(), Some(ActionErrorKind::Validation(_))));

        let counts = datastore.search_csv(&table).fields(["count"]).distinct().sort([Order::ascending("count")]);
        assert_eq!(counts.send().await.unwrap().records.as_str(), "1\n2\n3\n");
        let counts = datastore.search_tsv(&table).fields(["count"]).distinct().sort([Order::ascending("count")]);
        assert_eq!(counts.send().await.unwrap().records.as_str(), "1\n2\n3\n");
        // CKAN can't count records when it returns them as lists and compares them.
        let counts = || datastore.search_lists(&table).fields(["count"]).distinct();
        assert!(matches!(counts().send().await.unwrap_err().kind(), Some(ActionErrorKind::Validation(_))));
        let mut counts = of_lists(counts().without_total().send().await.unwrap().records);
        counts.sort_unstable();
        assert_eq!(counts, ["1", "2", "3"]);
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_table_whose_field_has_a_name_that_ckan_uses_is_read_as_lists() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let fields = [("j", FieldType::Integer), ("select_cols", FieldType::Integer)];
        let table = tables.table(&fields, [Record::default().with("j", 1).with("select_cols", 2)]).await;
        assert!(tables.client.datastore().search(&table).send().await.is_err(), "{}", site.release.name);
        let lists = tables.client.datastore().search_lists(&table).send().await.unwrap();
        assert_eq!(lists.records[0].iter().map(ToString::to_string).collect::<Vec<_>>(), ["1", "1", "2"]);
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_sql_query_joins_tables_and_says_when_there_is_more() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let [first, second] = [tables.stations(&["East", "West"]).await, tables.stations(&["West", "North"]).await];
        let datastore = tables.client.datastore();
        let joined = format!(r#"SELECT a.station, a.count + b.count AS "sum" FROM "{first}" a JOIN "{second}" b USING (station)"#);
        let found = datastore.search_sql(&*joined).send().await.unwrap();
        assert_eq!(found.records, [Record::default().with("station", "West").with("sum", 3)]);
        assert!(!found.records_truncated);
        let many = datastore.search_sql("SELECT * FROM generate_series(1, 401) AS n").send().await.unwrap();
        assert_eq!((many.records.len(), many.records_truncated), (400, true));
        let digits = datastore.search_sql("SELECT 1.50 AS n").send().await.unwrap();
        let expected = if site.release.name == "2.10" { r#""1.50""# } else { "1.50" };
        assert_eq!(digits.records[0].get("n").unwrap().to_string(), expected);
        let refused = datastore.search_sql(format!(r#"DELETE FROM "{first}""#)).send().await.unwrap_err();
        assert!(matches!(refused.kind(), Some(ActionErrorKind::Validation(_))));
        assert_eq!(tables.ids(&first).await, [1, 2]);
        tables.purge().await;
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_description_of_a_table_leaves_out_what_is_not_wanted() {
    for site in sites() {
        let client = admin(&site).await;
        let info = client.datastore().info("seeded_readings").send().await.unwrap();
        let meta = info.meta.unwrap();
        let (_, table) = site.resources().find(|(name, _)| *name == "table").unwrap();
        assert_eq!((meta.id, meta.count, meta.table_type), (RecordId::from(table), Some(4), Some(TableType::Table)));
        assert_eq!(meta.aliases, [TableAlias::from("seeded_readings")]);
        assert_eq!(info.fields.len(), 6);
        let schema = info.fields[1].schema.as_ref().unwrap();
        assert_eq!((schema.native_type.as_str(), schema.is_index), ("numeric", false));

        let fields = client.datastore().info(table).without_meta().without_fields_schema().send().await;
        if site.release.name == "2.12" {
            let info = fields.unwrap();
            assert_eq!((info.meta, info.fields[1].schema.clone()), (None, None));
        } else {
            assert!(matches!(fields, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        }
    }
}
