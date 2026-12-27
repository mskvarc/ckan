//! What the tests of tables share: a dataset for one test's tables.

use crate::site::unused_name;
use ckan::{
    client::{Client, ReqwestTransport},
    model::{DatasetDraft, FieldDraft, FieldType, Record, RecordId, TableResourceDraft},
};
use serde::Deserialize;

/// A sysadmin's client, and a dataset for a test's tables.
pub(crate) struct Tables {
    pub(crate) client: Client<ReqwestTransport>,
    dataset: RecordId,
}

impl Tables {
    /// A new dataset on the client's site.
    pub(crate) async fn new(client: Client<ReqwestTransport>) -> Tables {
        let draft = DatasetDraft::builder()
            .name(unused_name("tables"))
            .owner_org("seeded-organization")
            .build()
            .unwrap();
        let dataset = client.datasets().create(&draft).send().await.unwrap().id;
        Tables { client, dataset }
    }

    /// The dataset the tables belong to.
    pub(crate) const fn dataset(&self) -> &RecordId {
        &self.dataset
    }

    /// A resource for a new table in the dataset.
    pub(crate) fn resource(&self, name: &str) -> TableResourceDraft {
        TableResourceDraft::builder(&self.dataset).name(name).build()
    }

    /// A new table without a primary key.
    pub(crate) async fn table(&self, fields: &[(&str, FieldType)], records: impl IntoIterator<Item = Record>) -> RecordId {
        let resource = self.resource("table");
        let fields = fields.iter().map(|(name, field_type)| FieldDraft::from((*name, field_type.clone())));
        let created = self.client.datastore().create_with_resource(&resource).fields(fields).records(records);
        created.send().await.unwrap().resource_id
    }

    /// A new table of stations, with their name as the key and a count from 1 on.
    pub(crate) async fn stations(&self, names: &[&str]) -> RecordId {
        let resource = self.resource("stations");
        let records = (1..).zip(names).map(|(count, name)| station(name, count));
        let created = self
            .client
            .datastore()
            .create_with_resource(&resource)
            .fields([("station", FieldType::Text), ("count", FieldType::Integer)])
            .primary_key(["station"])
            .records(records);
        created.send().await.unwrap().resource_id
    }

    /// The numbers of all the records in a table, in order.
    pub(crate) async fn ids(&self, table: &RecordId) -> Vec<u64> {
        ids(&self.client.datastore().search(table).send().await.unwrap().records)
    }

    /// Deletes the dataset together with its tables.
    pub(crate) async fn purge(self) {
        self.client.datasets().purge(&self.dataset).send().await.unwrap();
    }
}

/// A record for a table of stations.
pub(crate) fn station(name: &str, count: u32) -> Record {
    Record::default().with("station", name).with("count", count)
}

/// The numbers CKAN gave the records.
pub(crate) fn ids(records: &[Record]) -> Vec<u64> {
    #[derive(Deserialize)]
    struct Numbered {
        #[serde(rename = "_id")]
        id: u64,
    }
    records.iter().map(|record| record.read::<Numbered>().unwrap().id).collect()
}
