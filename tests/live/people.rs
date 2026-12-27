//! What the tests of groups and users share: a user of their own, and an image.

use crate::site::unused_name;
use ckan::{
    client::{Client, ReqwestTransport},
    http::{FileStream, Upload},
    model::{User, UserDraft},
};
use std::io::Cursor;
use tokio_util::io::ReaderStream;

/// The password of every user the tests create.
pub(crate) const PASSWORD: &str = "throwaway-password";

/// A user draft with an address of its own.
pub(crate) fn draft(name: &str) -> UserDraft {
    UserDraft::builder().name(name).email(format!("{name}@example.org")).build().unwrap()
}

/// A new user, and a client for that user. The test deletes the user, but CKAN keeps the name.
pub(crate) async fn newcomer(admin: &Client<ReqwestTransport>, label: &str) -> (User, Client<ReqwestTransport>) {
    let user = admin.users().create(&draft(&unused_name(label)), PASSWORD).send().await.unwrap();
    let token = admin.api_tokens().create(&user.id, "live").send().await.unwrap().token;
    (user, admin.with_token(token))
}

/// The start of a one-pixel image, which is enough for CKAN to take it for an image.
pub(crate) fn pixel() -> Vec<u8> {
    b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89".to_vec()
}

/// An image file.
pub(crate) fn image(name: &str) -> Upload {
    Upload::new(name, pixel())
}

/// An image file that's uploaded piece by piece.
pub(crate) fn image_stream(name: &str) -> FileStream {
    FileStream::new(name, pixel().len() as u64, ReaderStream::new(Cursor::new(pixel())))
}

/// What an image's address answers with.
pub(crate) async fn shown(address: &str) -> (u16, Vec<u8>) {
    let answer = reqwest::get(address).await.unwrap();
    (answer.status().as_u16(), answer.bytes().await.unwrap().to_vec())
}
