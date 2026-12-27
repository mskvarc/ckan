//! Defines an operation for a plugin's action, and sends it the way the crate sends its own.

use crate::{recorded::recorded, release::supported, replay::Replay};
use ckan::{
    client::ClientError,
    http::{
        ActionErrorKind,
        SiteProfile,
        Unsupported,
        operation::{ActionName, Arguments, ArgumentsError, Operation, Requirement, SiteReaction},
    },
    model::{RawJson, ShapeError},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// `datapusher_status`, of the `datapusher` plugin.
#[derive(Debug, Serialize)]
struct PusherStatus<'a> {
    resource_id: &'a str,
}

/// The part of the answer we need here.
#[derive(Debug, Deserialize)]
struct Push {
    status: String,
    job_url: String,
}

impl Operation for PusherStatus<'_> {
    type Output = Push;

    fn action(&self) -> ActionName {
        ActionName::from_static("datapusher_status")
    }

    fn arguments(&self, _: &SiteProfile) -> Result<Arguments, ArgumentsError> {
        Arguments::try_new(self)
    }

    fn requirement(&self) -> Requirement {
        Requirement::plugin("datapusher", SiteReaction::Refuses)
    }

    fn read(&self, result: RawJson) -> Result<Push, ShapeError> {
        result.read()
    }
}

#[tokio::test]
async fn an_operation_of_the_caller_is_sent_and_read() {
    for release in supported() {
        let exchange = &recorded(&release.name)["datapusher_status"];
        let recorded = exchange.response.result().unwrap();
        let (client, replay) = Replay::client(exchange);
        let push = client.send(&PusherStatus { resource_id: "a-resource" }).await.unwrap();
        assert_eq!(push.status, recorded["status"]);
        assert_eq!(push.job_url, recorded["job_url"]);

        let requests = replay.requests();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].uri().path(), "/api/3/action/datapusher_status");
        assert_eq!(
            serde_json::from_slice::<Value>(requests[0].body()).unwrap(),
            json!({ "resource_id": "a-resource" })
        );
    }
}

#[tokio::test]
async fn its_error_is_read_as_any_other() {
    for release in supported() {
        let (client, _) = Replay::client(&recorded(&release.name)["datapusher_status.never-submitted"]);
        let error = client.send(&PusherStatus { resource_id: "a-resource" }).await.unwrap_err();
        assert_eq!(error.kind(), Some(&ActionErrorKind::NotFound));
    }
}

#[tokio::test]
async fn it_is_not_sent_to_a_site_without_the_plugin() {
    let (client, replay) = Replay::client(&recorded("2.12")["datapusher_status"]);
    let client = client.with_profile(SiteProfile::builder().plugins(["datastore"]).build());
    let refused = client.send(&PusherStatus { resource_id: "a-resource" }).await;
    assert!(matches!(refused, Err(ClientError::Unsupported(Unsupported::MissingPlugin { .. }))));
    assert!(replay.requests().is_empty());
}
