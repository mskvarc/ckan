//! Operations on files that a site stores.

use crate::{
    operations::profile,
    recorded::recorded,
    release::supported,
    replay::{assert_request, assert_whole, exchanges, read, replayed, sent},
};
use ckan::{
    http::{
        ActionErrorKind,
        ApiEndpoint,
        RequestError,
        ResponseError,
        SiteProfile,
        Unsupported,
        Upload,
        download::FileDownload,
        operation::{FileCreate, FileDelete, FileOwnerScan, FileOwnerScanSelf, FileOwnershipTransfer, FilePin, FileRegister, FileRename, FileShow, FileUnpin},
    },
    model::{FileField, FileOrder, FileOwner, FileOwnerType},
};
use jiff::Timestamp;
use mediatype::{MediaType, names};

/// The endpoint of a site when we know this `profile` of it.
fn endpoint(profile: SiteProfile) -> ApiEndpoint {
    let site = ApiEndpoint::builder().base_url("https://data.example.org".parse().unwrap());
    site.profile(profile).build().unwrap()
}

/// The file the recorder uploads, which it sends as text.
fn text(file_name: &str) -> Upload {
    Upload::new(file_name, "An invented file.\n").with_media_type(&MediaType::new(names::TEXT, names::PLAIN))
}

#[test]
fn a_file_is_uploaded_and_shown() {
    for exchange in exchanges("file_create") {
        let create = FileCreate::builder().upload(text("recorded.txt")).name("recorded-file.txt").storage("default");
        let file = replayed(&create.build(), &exchange);
        assert_whole(&file, exchange.response.success());
        assert_eq!((file.size, file.content_type.as_str(), file.algorithm.as_str()), (18, "text/plain", "md5"));
        assert_eq!((file.owner_type, file.pinned), (Some(FileOwnerType::User), false));
        let created: Timestamp = exchange.response.success()["created"].as_str().unwrap().parse().unwrap();
        assert_eq!(file.created, created);
        assert!(file.other.is_empty());
    }
    for exchange in exchanges("file_show") {
        let file = replayed(&FileShow::builder(sent(&exchange, "/body/id")).build(), &exchange);
        assert_whole(&file, exchange.response.success());
    }
}

#[test]
fn a_file_without_a_name_gets_one_that_ckan_makes_of_the_name_of_the_upload() {
    let create = || FileCreate::builder().upload(text("Übersicht 2025 (neu).TXT")).storage("default").build();
    for exchange in exchanges("file_create.unnamed") {
        let file = replayed(&create(), &exchange);
        assert_eq!((&*file.name, file.location.as_str()), ("ubersicht-2025-neu.txt", "ubersicht-2025-neu.txt"));
    }
    for exchange in exchanges("file_create.again") {
        assert_request(&create(), &exchange);
        let refused = read(&create(), &exchange);
        assert!(matches!(refused, Err(ResponseError::Action { error, .. }) if matches!(error.kind, ActionErrorKind::Validation(_))));
    }
}

#[test]
fn a_file_is_renamed_pinned_and_deleted() {
    for exchange in exchanges("file_rename") {
        let file = replayed(&FileRename::builder(sent(&exchange, "/body/id"), "renamed.txt").build(), &exchange);
        assert_eq!((&*file.name, file.location.as_str()), ("renamed.txt", "recorded-file.txt"));
    }
    for exchange in exchanges("file_pin") {
        assert!(replayed(&FilePin::builder(sent(&exchange, "/body/id")).build(), &exchange).pinned);
    }
    for exchange in exchanges("file_unpin") {
        assert!(!replayed(&FileUnpin::builder(sent(&exchange, "/body/id")).build(), &exchange).pinned);
    }
    for exchange in exchanges("file_delete") {
        let file = replayed(&FileDelete::builder(sent(&exchange, "/body/id")).build(), &exchange);
        assert_whole(&file, exchange.response.success());
    }
    for exchange in exchanges("file_register") {
        let register = FileRegister::builder("recorded-untracked.txt").storage("default").build();
        assert_whole(&replayed(&register, &exchange), exchange.response.success());
    }
}

#[test]
fn a_file_is_given_to_a_dataset_which_a_pinned_one_is_only_by_force() {
    for exchange in exchanges("file_ownership_transfer.pinned") {
        let owner = FileOwner::dataset(sent(&exchange, "/body/owner_id"));
        let transfer = FileOwnershipTransfer::builder(sent(&exchange, "/body/id"), owner).build();
        assert_request(&transfer, &exchange);
        assert!(matches!(read(&transfer, &exchange), Err(ResponseError::Action { .. })));
    }
    for exchange in exchanges("file_ownership_transfer") {
        let owner_id = sent(&exchange, "/body/owner_id");
        let transfer = FileOwnershipTransfer::builder(sent(&exchange, "/body/id"), FileOwner::dataset(owner_id))
            .force()
            .pin();
        let file = replayed(&transfer.build(), &exchange);
        assert_whole(&file, exchange.response.success());
        assert_eq!((file.owner_type, file.owner_id.unwrap().as_str()), (Some(FileOwnerType::Package), owner_id));
        assert!(file.pinned);
    }
}

#[test]
fn the_files_of_a_record_are_found_by_its_id_alone() {
    let sort = || [FileOrder::descending(FileField::Created), FileOrder::ascending(FileField::Name)];
    for exchange in exchanges("file_owner_scan") {
        let scan = FileOwnerScan::builder(FileOwner::dataset(sent(&exchange, "/body/owner_id")));
        let found = replayed(&scan.start(0).rows(5).sort(sort()).build(), &exchange);
        assert_whole(&found, exchange.response.success());
        assert_eq!((found.count, found.results.len()), (1, 1));
    }
    for exchange in exchanges("file_owner_scan.by-name") {
        assert_eq!(
            replayed(&FileOwnerScan::builder(FileOwner::dataset("seeded-dataset")).build(), &exchange).count,
            0
        );
    }
    for exchange in exchanges("file_owner_scan.own") {
        assert_eq!(replayed(&FileOwnerScanSelf::builder().build(), &exchange).results, []);
    }
}

#[test]
fn a_site_before_2_12_gets_no_call_about_files_and_one_that_is_not_known_does() {
    let show = FileShow::builder("any").build();
    for release in supported() {
        let known = endpoint(profile(&release));
        let (call, download) = (known.request(&show), known.download_request(&FileDownload::new("any")));
        if release.name == "2.12" {
            assert!(call.is_ok());
            assert_eq!(download.unwrap().uri().path(), "/file/download/any");
            continue;
        }
        assert!(matches!(call, Err(RequestError::Unsupported(Unsupported::OlderRelease { .. }))));
        assert!(matches!(download, Err(RequestError::Unsupported(Unsupported::OlderRelease { .. }))));
        // An older site says clearly that it doesn't have the action.
        let exchange = &recorded(&release.name)["file_show.older-site"];
        assert!(matches!(read(&show, exchange), Err(ResponseError::BadRequest { .. })));
    }
    let unknown = endpoint(SiteProfile::unknown());
    assert!(unknown.request(&show).is_ok());
    assert!(unknown.download_request(&FileDownload::new("any")).is_ok());
}
