//! A script as a client's transport.

use crate::{
    client::{StreamingTransport, Transport},
    http::RequestBody,
    scripted::Script,
};
use bytes::Bytes;
use http::{Request, Response};
use http_body_util::BodyExt;
use std::{future::ready, io};

impl Transport for Script {
    /// The error you get when a file you upload piece by piece can't be read. Nothing else fails.
    type Error = io::Error;

    fn send(&self, request: Request<Bytes>) -> impl Future<Output = Result<Response<Bytes>, io::Error>> + Send {
        ready(Ok(self.respond(request)))
    }
}

impl StreamingTransport for Script {
    type Body = RequestBody;

    async fn send_streaming(&self, request: Request<RequestBody>) -> Result<Response<RequestBody>, io::Error> {
        let (head, body) = request.into_parts();
        let body = body.collect().await?.to_bytes();
        Ok(self.respond(Request::from_parts(head, body)).map(RequestBody::from))
    }
}
