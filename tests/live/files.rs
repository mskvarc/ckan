//! Files that a site stores, on every test site that has them.

use crate::{
    container::put_file,
    pieces::Pieces,
    site::{Site, admin, sites, unused_name},
};
use ckan::{
    client::{Client, ClientError, ReqwestTransport},
    http::{ActionErrorKind, FileStream, ResponseError, Unsupported, Upload},
    model::{File, FileField, FileOrder, FileOwner, FileOwnerType},
};

/// The sites whose release has files, each with a sysadmin's client.
async fn sites_with_files() -> Vec<(Site, Client<ReqwestTransport>)> {
    let mut found = Vec::new();
    for site in sites().into_iter().filter(|site| site.release.name == "2.12") {
        let client = admin(&site).await;
        found.push((site, client));
    }
    found
}

/// Uploads a file with one line of text.
async fn uploaded(client: &Client<ReqwestTransport>, name: &str) -> File {
    client.files().create().upload(Upload::new(name, "a line\n")).send().await.unwrap()
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_older_site_has_no_files() {
    for site in sites().into_iter().filter(|site| site.release.name != "2.12") {
        let known = admin(&site).await;
        let unsent = known.files().show("any").send().await;
        assert!(matches!(unsent, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        let unsent = known.files().create().send_streaming(FileStream::new("a.txt", 9, Pieces::of(9))).await;
        assert!(matches!(unsent, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));
        let unsent = known.files().download("any").send().await;
        assert!(matches!(unsent, Err(ClientError::Unsupported(Unsupported::OlderRelease { .. }))));

        // A client that doesn't know the release gets a clear answer.
        let unknown = site.anonymous();
        let refused = unknown.files().show("any").send().await;
        assert!(matches!(refused, Err(ClientError::Response(ResponseError::BadRequest { .. }))));
        let refused = unknown.files().download("any").send().await.unwrap_err();
        assert!(matches!(refused, ClientError::Response(ResponseError::NoFile { response }) if response.status() == 404));
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_file_is_uploaded_renamed_downloaded_and_deleted() {
    for (site, client) in sites_with_files().await {
        let files = client.files();
        let name = unused_name("report");
        let created = files
            .create()
            .upload(Upload::new("a.txt", "Übersicht\n"))
            .name(format!("../../{} (neu).TXT", name.to_uppercase()))
            .storage("default")
            .send()
            .await
            .unwrap();
        assert_eq!(
            (created.name.clone(), created.location.as_str()),
            (format!("{name}-neu.txt"), &*format!("{name}-neu.txt"))
        );
        assert_eq!(
            (created.size, created.content_type.as_str(), created.owner_type.clone()),
            (11, "text/plain", Some(FileOwnerType::User))
        );
        assert_eq!(files.show(&created.id).send().await.unwrap(), created);

        // Another file can't have the same place, but it can have the same name.
        let taken = files.create().upload(Upload::new(&*created.name, "b")).send().await.unwrap_err();
        assert!(matches!(taken.kind(), Some(ActionErrorKind::Validation(_))));
        let renamed = files.rename(&created.id, "Zwei Drei.md").send().await.unwrap();
        assert_eq!((&*renamed.name, &renamed.location), ("zwei-drei.md", &created.location));

        let whole = files.download(&created.id).send().await.unwrap();
        assert_eq!(
            (&*whole.content, whole.media_type().unwrap().essence().to_string()),
            ("Übersicht\n".as_bytes(), "text/plain".to_owned())
        );
        // A file you're not allowed to see gives you the same page as one that doesn't exist.
        for client in [site.anonymous(), site.client("org-editor")] {
            let refused = client.files().download(&created.id).send().await.unwrap_err();
            assert!(matches!(refused, ClientError::Response(ResponseError::NoFile { response }) if response.status() == 404));
            let refused = client.files().show(&created.id).send().await.unwrap_err();
            assert_eq!(refused.kind(), Some(&ActionErrorKind::Authorization));
        }

        assert_eq!(files.delete(&created.id).send().await.unwrap().id, created.id);
        assert_eq!(files.show(&created.id).send().await.unwrap_err().kind(), Some(&ActionErrorKind::NotFound));
        assert!(files.download(&created.id).send().await.is_err());
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_file_goes_up_and_comes_back_piece_by_piece() {
    /// 5 MB, in pieces of 64 KB.
    const SIZE: u64 = 5 * 1024 * 1024;
    for (_, client) in sites_with_files().await {
        let files = client.files();
        let name = unused_name("large");
        let created = files
            .create()
            .name(&*name)
            .send_streaming(FileStream::new("large.bin", SIZE, Pieces::of(SIZE)))
            .await
            .unwrap();
        assert_eq!((&created.name, created.size), (&name, SIZE));
        let mut download = files.download(&created.id).stream().await.unwrap();
        assert_eq!(download.remaining(), Some(SIZE));
        let mut expected = Pieces::of(SIZE);
        while let Some(piece) = download.next().await {
            expected.assert_continues_with(&piece.unwrap());
        }
        expected.assert_at_end();
        files.delete(created.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn an_empty_file_is_one() {
    for (_, client) in sites_with_files().await {
        let created = client.files().create().upload(Upload::new(unused_name("empty"), "")).send().await.unwrap();
        assert_eq!(created.size, 0);
        assert!(client.files().download(&created.id).send().await.unwrap().content.is_empty());
        client.files().delete(created.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_pinned_file_is_given_away_only_by_force() {
    for (site, client) in sites_with_files().await {
        let files = client.files();
        let created = uploaded(&client, &unused_name("pinned.txt")).await;
        let user = client.users().show("org-editor").send().await.unwrap().id;
        assert!(files.pin(&created.id).send().await.unwrap().pinned);
        let refused = files.ownership_transfer(&created.id, FileOwner::user(&user)).send().await.unwrap_err();
        assert!(matches!(refused.kind(), Some(ActionErrorKind::Validation(errors)) if !errors.of(["force"]).is_empty()));

        // Afterwards the file isn't pinned any more, unless the call says so.
        let given = files.ownership_transfer(&created.id, FileOwner::user(&user)).force().send().await.unwrap();
        assert_eq!((given.owner_id.as_ref(), given.pinned), (Some(&user), false));
        let given = files.ownership_transfer(&created.id, FileOwner::user(&user)).pin().send().await.unwrap();
        assert!(given.pinned);
        assert!(!files.unpin(&created.id).send().await.unwrap().pinned);

        // The new owner is allowed to do everything with it.
        let owner = site.client("org-editor");
        assert_eq!(owner.files().show(&created.id).send().await.unwrap().id, created.id);
        assert_eq!(owner.files().download(&created.id).send().await.unwrap().content, "a line\n");
        owner.files().delete(&created.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_files_of_a_record_are_listed_when_it_is_named_by_its_id() {
    for (_, client) in sites_with_files().await {
        let files = client.files();
        let dataset = client.datasets().show("seeded-dataset").send().await.unwrap().id;
        let label = unused_name("listed");
        let mut created = Vec::new();
        for part in ["c", "a", "b"] {
            let file = uploaded(&client, &format!("{label}-{part}.txt")).await;
            files.ownership_transfer(&file.id, FileOwner::dataset(&dataset)).send().await.unwrap();
            created.push(file.id);
        }
        let of_dataset = || files.owner_scan(FileOwner::dataset(&dataset));
        let found = of_dataset().send().await.unwrap();
        assert_eq!((found.count, found.results[0].name.clone()), (3, format!("{label}-a.txt")));
        let latest = of_dataset().sort([FileOrder::descending(FileField::Created)]).rows(1).send().await.unwrap();
        assert_eq!((latest.count, latest.results.len(), &latest.results[0].id), (3, 1, &created[2]));
        let by_place = [FileOrder::ascending(FileField::Storage), FileOrder::descending(FileField::Location)];
        let second = of_dataset().sort(by_place).start(1).rows(1).send().await.unwrap();
        assert_eq!(second.results[0].id, created[2]);
        for field in [FileField::Name, FileField::Size, FileField::Hash, FileField::Pinned] {
            assert_eq!(of_dataset().sort([FileOrder::ascending(field)]).send().await.unwrap().count, 3, "{field:?}");
        }

        // CKAN takes a name for an id in both calls, so the file then belongs to something that doesn't exist.
        let by_name = || FileOwner::dataset("seeded-dataset");
        assert_eq!(files.owner_scan(by_name()).send().await.unwrap().count, 0);
        files.ownership_transfer(&created[0], by_name()).send().await.unwrap();
        assert_eq!(of_dataset().send().await.unwrap().count, 2);
        assert_eq!(files.owner_scan(by_name()).send().await.unwrap().count, 1);
        for id in created {
            files.delete(id).send().await.unwrap();
        }
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn the_files_of_the_caller_are_listed_without_an_owner() {
    for (site, client) in sites_with_files().await {
        let user = client.users().show("outsider").send().await.unwrap().id;
        let created = uploaded(&client, &unused_name("own.txt")).await;
        let own = client
            .files()
            .owner_scan_self()
            .start(0)
            .rows(1000)
            .sort([FileOrder::ascending(FileField::Name)]);
        assert!(own.send().await.unwrap().results.iter().any(|file| file.id == created.id));
        client.files().ownership_transfer(&created.id, FileOwner::user(user)).send().await.unwrap();
        let own = site.client("outsider").files().owner_scan_self().send().await.unwrap();
        assert_eq!((own.count, &own.results[0].id), (1, &created.id));
        assert!(site.anonymous().files().owner_scan_self().send().await.is_err());
        client.files().delete(created.id).send().await.unwrap();
    }
}

#[tokio::test]
#[ignore = "needs the test sites"]
async fn a_file_that_is_in_a_storage_already_is_registered() {
    for (site, client) in sites_with_files().await {
        let files = client.files();
        let location = format!("{}.txt", unused_name("untracked"));
        put_file(&site, &location);
        let registered = files.register(&*location).storage("default").send().await.unwrap();
        assert_eq!((registered.location.as_str(), registered.size), (&*location, 10));
        assert_eq!(files.download(&registered.id).send().await.unwrap().content, "untracked\n");
        let again = files.register(&*location).send().await.unwrap_err();
        assert!(matches!(again.kind(), Some(ActionErrorKind::Validation(_))));
        let missing = files.register(unused_name("missing")).send().await.unwrap_err();
        assert_eq!(missing.kind(), Some(&ActionErrorKind::NotFound));
        files.delete(registered.id).send().await.unwrap();
    }
}
