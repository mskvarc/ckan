//! Searching, listing and paging datasets, on every test site.

use crate::{
    datasets::{ORGANIZATION, draft},
    site::{admin, sites, unused_name},
};
use ckan::{
    client::{Client, ClientError, ReqwestError, ReqwestTransport},
    http::ActionErrorKind,
    model::{DatasetDraft, DatasetName, OtherFields},
    query::solr::{Order, Query, field, text},
};
use futures_util::TryStreamExt;
use std::collections::BTreeSet;

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_search_solr_cannot_run_is_an_error_with_its_kind() {
    for site in sites() {
        let client = site.anonymous();
        let unbalanced = found(&client, Query::verbatim("title:(")).await.unwrap_err();
        assert_eq!(unbalanced.kind(), Some(&ActionErrorKind::Search));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_lists_of_datasets_have_the_seeded_ones() {
    for site in sites() {
        let client = site.anonymous();
        let datasets = client.datasets();
        let names = datasets.list().send().await.unwrap();
        assert!(names.iter().any(|name| name.as_str() == "seeded-dataset"));
        assert!(!names.iter().any(|name| name.as_str() == "seeded-private-dataset"));
        assert_eq!(datasets.list().limit(1).offset(1).send().await.unwrap().len(), 1);

        let suggestions = datasets.autocomplete("seeded-rel").limit(1).send().await.unwrap();
        assert_eq!(suggestions[0].name.as_str(), "seeded-related-dataset");

        let latest = datasets.current_list_with_resources().limit(1).offset(0).send().await.unwrap();
        assert_eq!(latest.len(), 1);
    }
}

/// The names of the datasets a query finds.
async fn found(client: &Client<ReqwestTransport>, query: Query) -> Result<Vec<String>, ClientError<ReqwestError>> {
    let found = client.datasets().search().q(query).rows(20).send().await?;
    Ok(found.results.into_iter().map(|dataset| dataset.name.to_string()).collect())
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_text_with_every_special_character_finds_the_dataset_it_should() {
    /// Every character and word that means something to Solr or CKAN, in a title no other dataset has.
    const TITLE: &str = r#"Zink 1:2 (C++) "quoted" a/b ~x^2 [y] {z} {!join} 100% \back *star* what? c&&d e||f !g -h +i _query_:j AND OR NOT TO"#;
    for site in sites() {
        let client = admin(&site).await;
        let name = unused_name("special");
        let special = DatasetDraft::builder()
            .name(&*name)
            .title(TITLE)
            .extras([("remark: odd (key)", TITLE)])
            .owner_org(ORGANIZATION)
            .build()
            .unwrap();
        client.datasets().create(&special).send().await.unwrap();
        let queries = [
            text(TITLE),
            field("title_string").is(TITLE),
            field("title_string").any_of([TITLE, "another"]),
            field("title_string").starts_with(&TITLE[..60]),
            field("title_string").range(TITLE..=TITLE),
            field("title").is(TITLE),
            field("title").words(TITLE),
            field("extras_remarkoddkey").is(TITLE),
            text(TITLE) & field("title_string").is(TITLE) & !field("title_string").is("another"),
            field("title_string").is("another") | field("title_string").is(TITLE),
        ];
        for query in queries {
            let printed = query.to_string();
            let names = found(&client, query)
                .await
                .unwrap_or_else(|error| panic!("{}: {printed}: {error:?}", site.release.name));
            assert_eq!(names, [&*name], "{}: {printed}", site.release.name);
        }

        // One character less or more makes it another title.
        for other in [&TITLE[1..], &TITLE[..TITLE.len() - 1], &format!("{TITLE}!")] {
            assert_eq!(found(&client, field("title_string").is(other)).await.unwrap(), [""; 0]);
        }
        // Each part finds the dataset on its own too, whatever characters it has.
        for word in TITLE.split(' ').filter(|word| word.contains(char::is_alphanumeric)) {
            let query = text(&format!("Zink {word}")) & field("name").is(&*name);
            assert_eq!(found(&client, query).await.unwrap(), [&*name], "{}: {word}", site.release.name);
        }
        client.datasets().purge(&*name).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_search_is_narrowed_sorted_and_counted() {
    for site in sites() {
        let client = admin(&site).await;
        let found = client
            .datasets()
            .search()
            .fq_list([field("name").starts_with("seeded-"), field("organization").is(ORGANIZATION)])
            .sort([Order::ascending("name")])
            .include_private()
            .include_drafts()
            .include_deleted()
            .use_default_schema()
            .rows(2)
            .start(1)
            .facet_field(["organization", "res_format"])
            .facet_limit(1)
            .facet_mincount(1)
            .extras(OtherFields::default().with("ext_unused", "a"))
            .send()
            .await
            .unwrap();
        let names: Vec<&str> = found.results.iter().map(|dataset| dataset.name.as_str()).collect();
        assert_eq!((found.count, names), (3, vec!["seeded-private-dataset", "seeded-related-dataset"]));
        let organizations = &found.search_facets.of(&"organization".into()).unwrap().items;
        assert_eq!((organizations[0].name.as_str(), organizations[0].count), (ORGANIZATION, 3));
        assert_eq!(found.search_facets.of(&"res_format".into()).unwrap().items.len(), 1);

        let boosted = client
            .datasets()
            .search()
            .q(Query::verbatim("seeded dataset"))
            .def_type("edismax")
            .qf("title^2 name")
            .mm("100%")
            .tie(0.5)
            .bf("linear(1,1,0)")
            .boost("1.5")
            .send()
            .await
            .unwrap();
        assert_eq!(boosted.results[0].name.as_str(), "seeded-dataset");
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_pages_of_a_search_have_every_dataset_once_when_the_site_lowers_the_limit() {
    /// More than two pages, because the test sites return at most 20 datasets at a time.
    const DATASETS: usize = 45;
    for site in sites() {
        let client = admin(&site).await;
        let datasets = client.datasets();
        let title = unused_name("paged");
        let mut created = BTreeSet::new();
        for number in 0..DATASETS {
            let name = format!("{title}-{number}");
            datasets.create(&draft(&name, &title)).send().await.unwrap();
            created.insert(name);
        }

        let search = || datasets.search().q(field("title_string").is(&*title)).rows(1000);
        let mut pages = search().pages();
        let mut sizes = Vec::new();
        while let Some(page) = pages.next().await {
            let page = page.unwrap();
            assert_eq!(page.count, DATASETS as u64);
            sizes.push(page.results.len());
        }
        assert_eq!(sizes, [20, 20, 5], "release {}", site.release.name);
        let streamed: Vec<_> = search().pages().into_stream().try_collect().await.unwrap();
        assert_eq!(streamed.iter().map(|page| page.results.len()).collect::<Vec<_>>(), sizes);
        let names = streamed.iter().flat_map(|page| &page.results).map(|dataset| dataset.name.to_string());
        assert_eq!(names.collect::<BTreeSet<_>>(), created);

        // They all match equally well and have the same title, so only the order the client adds tells them apart.
        for orders in [None, Some([Order::ascending("title_string")])] {
            let search = match orders {
                None => search().pages(),
                Some(order) => search().sort(order).pages(),
            };
            let names: Vec<DatasetName> = search.try_collect().await.unwrap().into_iter().map(|dataset| dataset.name).collect();
            assert_eq!(names.len(), DATASETS);
            assert_eq!(names.iter().map(ToString::to_string).collect::<BTreeSet<_>>(), created);
        }
        for name in &created {
            datasets.purge(&**name).send().await.unwrap();
        }
    }
}
