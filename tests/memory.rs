//! How much memory a large file takes on its way through.
//!
//! The allocator counts every byte of the process, including the test's own site, so there's a single test here.

/// A large file that's never in memory as a whole.
#[cfg(test)]
#[path = "support/pieces.rs"]
mod pieces;

#[cfg(test)]
mod tests {
    use crate::pieces::Pieces;
    use bytes::Bytes;
    use ckan::{
        client::{Client, ReqwestTransport},
        http::{FileStream, Upload},
        model::ResourceDraft,
    };
    use peak_alloc::PeakAlloc;
    use std::future::poll_fn;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::{TcpListener, TcpStream},
    };

    #[global_allocator]
    static MEMORY: PeakAlloc = PeakAlloc;

    /// The file's size: 128 MB.
    const SIZE: u64 = 128 * 1024 * 1024;
    /// The most memory the file may take on top of what was already in use, on both sides together: 4 MB.
    const MOST: usize = 4 * 1024 * 1024;

    /// The answer to `resource_create`.
    const CREATED: &str = concat!(
        r#"{"success": true, "result": {"id": "a1b2", "package_id": "air", "position": 0, "url": "a", "name": null, "#,
        r#""description": null, "format": "", "hash": "", "size": null, "mimetype": null, "mimetype_inner": null, "#,
        r#""resource_type": null, "url_type": null, "cache_url": null, "cache_last_updated": null, "last_modified": null, "#,
        r#""metadata_modified": "2025-01-01T00:00:00", "state": "active"}}"#
    );

    /// Reads the head of a request, and returns the path and how much of the body is still to come.
    async fn head(connection: &mut TcpStream) -> (String, u64) {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(connection.read_u8().await.unwrap());
        }
        let head = String::from_utf8(head).unwrap().to_lowercase();
        let length = head.lines().find_map(|line| line.strip_prefix("content-length: "));
        let path = head.split(' ').nth(1).unwrap().to_owned();
        (path, length.map_or(0, |length| length.parse().unwrap()))
    }

    /// Answers one request: an upload is read and thrown away, and a download gets the large file.
    async fn answer(listener: &TcpListener) -> u64 {
        let (mut connection, _) = listener.accept().await.unwrap();
        let (path, length) = head(&mut connection).await;
        let mut buffer = vec![0; 65_536];
        let mut received = 0;
        while received < length {
            received += connection.read(&mut buffer).await.unwrap() as u64;
        }
        if path.ends_with("/download") {
            let head = format!("HTTP/1.1 200 OK\r\ncontent-length: {SIZE}\r\nconnection: close\r\n\r\n");
            connection.write_all(head.as_bytes()).await.unwrap();
            let mut file = Box::pin(Pieces::of(SIZE));
            while let Some(piece) = poll_fn(|context| futures_core::Stream::poll_next(file.as_mut(), context)).await {
                connection.write_all(&piece.unwrap()).await.unwrap();
            }
        } else {
            let head = format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n", CREATED.len());
            connection.write_all(head.as_bytes()).await.unwrap();
            connection.write_all(CREATED.as_bytes()).await.unwrap();
        }
        connection.shutdown().await.unwrap();
        received
    }

    /// The most memory in use from now on, on top of what's in use now.
    fn measured_from_here() -> impl Fn() -> usize {
        let before = MEMORY.current_usage();
        MEMORY.reset_peak_usage();
        move || MEMORY.peak_usage() - before
    }

    #[tokio::test]
    async fn a_large_file_is_uploaded_and_downloaded_in_little_memory() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let client = Client::builder()
            .base_url(format!("http://{}", listener.local_addr().unwrap()).parse().unwrap())
            .transport(ReqwestTransport::try_default().unwrap())
            .build()
            .unwrap();
        let draft = ResourceDraft::builder().build();
        let resources = client.resources();

        let peak = measured_from_here();
        let upload = resources
            .create("air", &draft)
            .send_streaming(FileStream::new("large.bin", SIZE, Pieces::of(SIZE)));
        let (created, received) = tokio::join!(upload, answer(&listener));
        created.unwrap();
        assert!(received > SIZE);
        println!("an upload of {SIZE} bytes takes {} bytes", peak());
        assert!(peak() < MOST);

        let peak = measured_from_here();
        let download = async {
            let mut download = resources.download("air", "a1b2").stream().await.unwrap();
            let mut expected = Pieces::of(SIZE);
            while let Some(piece) = download.next().await {
                expected.assert_continues_with(&piece.unwrap());
            }
            expected.assert_at_end();
        };
        tokio::join!(download, answer(&listener));
        println!("a download of {SIZE} bytes takes {} bytes", peak());
        assert!(peak() < MOST);

        // The same measurement does notice a file that's held in memory.
        let peak = measured_from_here();
        let whole = Upload::new("large.bin", Bytes::from(vec![0; usize::try_from(SIZE).unwrap()]));
        let (created, _) = tokio::join!(resources.create("air", &draft).upload(whole).send(), answer(&listener));
        created.unwrap();
        assert!(peak() > usize::try_from(SIZE).unwrap());
    }
}
