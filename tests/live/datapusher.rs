//! Files that the `DataPusher` loads into tables, on every test site.

use crate::{
    site::{admin, sites},
    tables::Tables,
};
use ckan::{
    client::{Client, ReqwestTransport},
    http::{ActionErrorKind, Upload},
    model::{DatapusherJob, RecordId, ResourceDraft},
};
use std::time::Duration;
use tokio::time::sleep;

/// The resource's job, once it's done.
async fn done(client: &Client<ReqwestTransport>, resource: &RecordId) -> DatapusherJob {
    for _ in 0..240 {
        let job = client.datapusher().status(resource).send().await.unwrap();
        match job.status.as_ref().unwrap().as_str() {
            "complete" => return job,
            "error" => panic!("the job failed: {job:?}"),
            _ => sleep(Duration::from_millis(500)).await,
        }
    }
    panic!("the DataPusher did not finish its job");
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_file_is_loaded_into_a_table() {
    for site in sites() {
        let tables = Tables::new(admin(&site).await).await;
        let client = &tables.client;
        let draft = ResourceDraft::builder().name("readings").format("csv").build();
        let file = Upload::new("readings.csv", "station,reading\nNorth,1.5\nSouth,2.5\n");
        let created = client.resources().create(tables.dataset(), &draft).upload(file).send().await.unwrap();
        let datapusher = client.datapusher();
        let before = datapusher.status(&created.id).send().await.unwrap_err();
        assert_eq!(before.kind(), Some(&ActionErrorKind::NotFound));

        assert!(datapusher.submit(&created.id).ignore_hash().send().await.unwrap());
        let job = done(client, &created.id).await;
        assert!(job.job_id.is_some() && job.last_updated.is_some() && job.task_info.is_some());
        // Whoever has the key can read and delete the job.
        let key = job.job_key.as_ref().unwrap().expose();
        assert!(!key.is_empty() && !format!("{job:?}").contains(key), "the key to the job is printed");
        let found = client.datastore().search(&created.id).send().await.unwrap();
        assert_eq!(
            (found.total, found.records[1].get("station").unwrap().to_string()),
            (Some(2), r#""South""#.to_owned())
        );

        // The DataPusher gives the resource a type of its own. The site then takes the file's address for a link, which
        // leads back to itself.
        assert!(datapusher.submit(&created.id).ignore_hash().set_url_type().send().await.unwrap());
        done(client, &created.id).await;
        let marked = client.resources().show(&created.id).send().await.unwrap();
        assert_eq!((marked.url_type, &marked.url), (Some("datapusher".into()), &created.url));
        assert!(client.resources().download(tables.dataset(), &created.id).send().await.is_err());

        assert!(!datapusher.submit("no-such-resource").send().await.unwrap());
        let refused = site.client("outsider").datapusher().submit(&created.id).send().await.unwrap_err();
        assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        tables.purge().await;
    }
}
