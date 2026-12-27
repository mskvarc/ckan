//! Where a redirect leads, and what may go there.

use bytes::Bytes;
use http::{
    Method,
    Request,
    Response,
    StatusCode,
    Uri,
    header::{ACCEPT, LOCATION},
};
use url::Url;

/// The request a redirect asks for. It's `None` when the response should be read as it is, because it isn't a redirect
/// or is one the client doesn't follow.
///
/// On the same origin the request is repeated as it was, even a `POST` after a 301 or 302. RFC 9110 section 15.4 lets a
/// client turn those into a `GET`, but that would lose the call's arguments.
///
/// An address that isn't a web address, such as an `ftp` one, is left to the caller.
///
/// Another origin gets neither the token, nor any other header the caller set for this site, nor a body. That's why
/// only a `GET`, which has no body, is followed there.
pub(crate) fn redirected<B>(request: &Request<Bytes>, response: &Response<B>) -> Option<Request<Bytes>> {
    let repeated = matches!(
        response.status(),
        StatusCode::MOVED_PERMANENTLY | StatusCode::FOUND | StatusCode::TEMPORARY_REDIRECT | StatusCode::PERMANENT_REDIRECT
    );
    let is_get = request.method() == Method::GET;
    if !(repeated || is_get && response.status() == StatusCode::SEE_OTHER) {
        return None;
    }
    let from = Url::parse(&request.uri().to_string()).ok()?;
    let to = from.join(response.headers().get(LOCATION)?.to_str().ok()?).ok()?;
    if !matches!(to.scheme(), "http" | "https") {
        return None;
    }
    let mut next = if to.origin() == from.origin() {
        // Cloned because the request is sent again. Its body is shared, not copied.
        request.clone()
    } else if is_get {
        without_what_is_for_the_site(request)
    } else {
        return None;
    };
    *next.uri_mut() = Uri::try_from(to.as_str()).ok()?;
    Some(next)
}

/// A `GET` that says only what kind of answer it takes.
fn without_what_is_for_the_site(request: &Request<Bytes>) -> Request<Bytes> {
    let mut next = Request::new(Bytes::new());
    if let Some(accept) = request.headers().get(ACCEPT) {
        // Cloned because the first request keeps its headers.
        next.headers_mut().insert(ACCEPT, accept.clone());
    }
    next
}

#[cfg(test)]
mod tests {
    use crate::http::redirect::redirected;
    use bytes::Bytes;
    use http::{Method, Request, Response};

    /// The token in the requests.
    const TOKEN: &str = "eyJhbGciOiJIUzI1NiJ9.e30.x";
    /// Where the requests go first.
    const FIRST: &str = "https://data.example.org/portal/first";

    /// A request with the token in the header `name`.
    fn request(method: Method, name: &str, body: &'static str) -> Request<Bytes> {
        Request::builder()
            .method(method)
            .uri(FIRST)
            .header("accept", "text/csv")
            .header(name, TOKEN)
            .header("x-gateway-key", "for this site alone")
            .body(Bytes::from_static(body.as_bytes()))
            .unwrap()
    }

    fn after(request: &Request<Bytes>, status: u16, location: &str) -> Option<Request<Bytes>> {
        redirected(
            request,
            &Response::builder().status(status).header("location", location).body(Bytes::new()).unwrap(),
        )
    }

    /// Addresses on a different origin than the first one: another host, another port, another scheme.
    const ELSEWHERE: [&str; 5] = [
        "https://files.example.org/portal/first",
        "https://data.example.org:8443/portal/first",
        "http://data.example.org/portal/first",
        "//files.example.org/a.csv",
        "https://data.example.org.evil.example/",
    ];

    #[test]
    fn a_call_is_repeated_whole_on_the_same_origin() {
        for status in [301, 302, 307, 308] {
            let sent = request(Method::POST, "authorization", r#"{"id":"a"}"#);
            let next = after(&sent, status, "../api/second?x=1").unwrap();
            assert_eq!(next.uri(), "https://data.example.org/api/second?x=1", "{status}");
            assert_eq!((next.method(), next.body(), next.headers()), (sent.method(), sent.body(), sent.headers()));
        }
    }

    #[test]
    fn the_default_port_written_out_is_the_same_origin() {
        let sent = request(Method::POST, "authorization", "{}");
        assert!(after(&sent, 308, "https://data.example.org:443/second").is_some());
    }

    #[test]
    fn a_call_never_goes_to_another_origin() {
        for location in ELSEWHERE {
            for status in [301, 302, 303, 307, 308] {
                assert!(
                    after(&request(Method::POST, "authorization", "{}"), status, location).is_none(),
                    "{status} {location}"
                );
            }
        }
    }

    #[test]
    fn a_download_goes_to_another_origin_without_the_token_in_any_header() {
        for name in ["authorization", "x-ckan-api-key"] {
            for location in ELSEWHERE {
                let next = after(&request(Method::GET, name, ""), 302, location).unwrap();
                let headers: Vec<_> = next.headers().iter().map(|(name, value)| (name.as_str(), value.to_str().unwrap())).collect();
                assert_eq!(headers, [("accept", "text/csv")], "{location}");
            }
        }
    }

    #[test]
    fn a_download_that_comes_back_does_not_get_the_token_again() {
        let away = after(&request(Method::GET, "authorization", ""), 302, ELSEWHERE[0]).unwrap();
        let back = after(&away, 302, FIRST).unwrap();
        assert_eq!(back.uri(), FIRST);
        assert!(!back.headers().contains_key("authorization"));
    }

    #[test]
    fn a_response_that_leads_nowhere_is_read_as_it_is() {
        let sent = request(Method::POST, "authorization", "{}");
        for status in [200, 300, 303, 304, 403] {
            assert!(after(&sent, status, "/second").is_none(), "{status}");
        }
        assert!(after(&sent, 302, "http://[").is_none());
        let download = request(Method::GET, "authorization", "");
        for location in ["ftp://files.example.org/a.csv", "file:///a.csv", "data:text/csv,a"] {
            assert!(after(&download, 302, location).is_none(), "{location}");
        }
        let without_location = Response::builder().status(302).body(Bytes::new()).unwrap();
        assert!(redirected(&sent, &without_location).is_none());
    }
}
