<h1 align="center">ckan</h1>

<p align="center">
  <strong>A typed <a href="https://ckan.org">CKAN</a> client for Rust.</strong><br>
  Search and publish datasets, upload and download files, query the DataStore, and manage organizations and users. It covers 170 actions, is tested against CKAN 2.10, 2.11 and 2.12, and works with <code>reqwest</code> or any other HTTP library.
</p>

<p align="center">
  <a href="#overview">Overview</a> ·
  <a href="#getting-started">Getting Started</a> ·
  <a href="#several-releases-at-once">Several Releases</a> ·
  <a href="#testing-your-code">Testing</a> ·
  <a href="#features">Features</a> ·
  <a href="#licence">Licence</a>
</p>

<p align="center">
  <a href="https://crates.io/crates/ckan"><img alt="crates.io" src="https://img.shields.io/crates/v/ckan"></a>
  <a href="https://docs.rs/ckan"><img alt="docs.rs" src="https://img.shields.io/docsrs/ckan"></a>
  <a href="#licence"><img alt="licence: MIT OR Apache-2.0" src="https://img.shields.io/badge/licence-MIT%20OR%20Apache--2.0-blue"></a>
  <img alt="msrv: 1.89" src="https://img.shields.io/badge/msrv-1.89-orange">
  <img alt="CKAN 2.10, 2.11 and 2.12" src="https://img.shields.io/badge/ckan-2.10%20%7C%202.11%20%7C%202.12-8a2be2">
</p>

<p align="center">
  <a href="https://github.com/mskvarc/ckan/actions/workflows/tests.yaml"><img alt="tests" src="https://github.com/mskvarc/ckan/actions/workflows/tests.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/ckan/actions/workflows/clippy.yaml"><img alt="clippy" src="https://github.com/mskvarc/ckan/actions/workflows/clippy.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/ckan/actions/workflows/live.yaml"><img alt="live" src="https://github.com/mskvarc/ckan/actions/workflows/live.yaml/badge.svg"></a>
  <a href="https://github.com/mskvarc/ckan/actions/workflows/deny.yaml"><img alt="deny" src="https://github.com/mskvarc/ckan/actions/workflows/deny.yaml/badge.svg"></a>
</p>

---

## Overview

CKAN is the software behind a lot of open data portals, and this crate lets you talk to them from Rust. You can search and publish datasets, upload and download files, fill and query DataStore tables, and look after organizations, users and activities.

It covers the actions of CKAN itself and of the plugins that ship with it, 170 in all. Three are left out: `site_read` exists only in 2.10 and always returns `true`, `get_site_user` is internal to CKAN, and `datapusher_hook` is the callback of the DataPusher service. If you need one of them, or an action of another plugin, you can add it by implementing a small trait, as the [`plugin_action`](examples/plugin_action.rs) example does.

- **Typed on both sides.** What you send and what you get back have separate types. You build queries from plain values and the crate does the escaping. If a portal adds fields of its own, they're kept, and you can read them into your own type.
- **Knows the releases apart.** An older site may ignore an argument it doesn't know, and with some calls it then deletes more than you asked it to. The crate knows which calls those are and won't send them there.
- **Any HTTP library.** `reqwest` works out of the box, and you can write a transport for anything else. With all features off, you still get the data model and the query languages.

## Getting Started

```toml
[dependencies]
anyhow = "1.0.105"
ckan = "1.0.0"
tokio = { version = "1.55.0", features = ["macros", "rt-multi-thread"] }
```

You don't need a token to search a portal:

```rust
use ckan::{
    client::{Client, ReqwestTransport},
    query::solr::{field, text},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = Client::builder()
        .base_url("https://demo.ckan.org".parse()?)
        .transport(ReqwestTransport::try_default()?)
        .build()?;

    let query = text("water") & field("res_format").is("CSV");
    let found = client.datasets().search().q(query).rows(10).send().await?;
    println!("{} datasets", found.count);
    for dataset in found.results {
        println!("{}: {}", dataset.name, dataset.title.unwrap_or_default());
    }
    Ok(())
}
```

You do need one to publish. This creates a dataset and uploads a file to it. CKAN expects the bare token, without `Bearer` in front, so pass it exactly as the portal gave it to you:

```rust
use ckan::{
    client::{Client, ReqwestTransport},
    http::Upload,
    model::{DatasetDraft, ResourceDraft},
};
use std::env;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = Client::builder()
        .base_url(env::var("CKAN_URL")?.parse()?)
        .token(env::var("CKAN_API_TOKEN")?.parse()?)
        .transport(ReqwestTransport::try_default()?)
        .build()?
        .detect()
        .await?;

    let draft = DatasetDraft::builder()
        .name("air-quality-2025")
        .title("Air quality 2025")
        .owner_org("environment-agency")
        .tags(["air"])
        .build()?;
    let dataset = client.datasets().create(&draft).send().await?;

    let readings = ResourceDraft::builder().name("Readings").build();
    let resource = client
        .resources()
        .create(&dataset.id, &readings)
        .upload(Upload::new("readings.csv", "station,NO2\nEast,21.5\n"))
        .send()
        .await?;
    println!("{}", resource.url);
    Ok(())
}
```

`ReqwestTransport::try_default()` waits up to 30 seconds for a connection and up to 5 minutes for a call to finish. Files you stream with `send_streaming()` or `stream()` can take as long as they need once they're connected.

If you want other settings, pass your own `reqwest::ClientBuilder` to `ReqwestTransport::try_new`. Set a timeout on it, because it has none by default, and a `user_agent` with the name of your program, because some portals turn away requests without one.

There's a small program for each of the main tasks in [examples](examples/):

| Example | Shows |
|---|---|
| [`search`](examples/search.rs) | Searching, counting by field, and going through every page |
| [`publish_dataset`](examples/publish_dataset.rs) | Publishing a dataset with a link and an uploaded file |
| [`change_dataset`](examples/change_dataset.rs) | Patching a dataset, changing it on a condition, and updating it |
| [`organization_members`](examples/organization_members.rs) | Organizations, and who has which role in them |
| [`datastore`](examples/datastore.rs) | Creating a table, filling it, querying it and emptying it |
| [`download`](examples/download.rs) | Downloading a file of any size, piece by piece |
| [`plugin_action`](examples/plugin_action.rs) | Calling an action the crate doesn't know |
| [`several_portals`](examples/several_portals.rs) | Working with portals on different releases at the same time |
| [`site_status`](examples/site_status.rs) | What a portal says about itself |

## Several Releases at Once

You use the same client and the same types for every release. Call `detect()` and the client asks the portal which release and plugins it has. From then on it knows what the portal can do:

- If you ask for something the portal can't do, you get an error that names the missing release or plugin, and nothing is sent.
- Some portals hide their release, and a few hide their plugins or their whole status. `detect()` still succeeds on those. A call that needs a newer release is then sent only if an older site would turn it down with a clear error. If an older site would misread it, you get an error instead. When you know the release, you can set it yourself with a `SiteProfile`.

Take `package_update`. If an update doesn't mention a dataset's resources, CKAN 2.12 keeps them, but older releases delete them. So the crate asks you to say which you want, and it never sends `Resources::Keep` to an older portal.

When a release has a bug that affects a call, the call's documentation names the release and says what to do instead. Portals on older or newer releases work too, as long as the actions you call are the same there. `SiteProfile::coverage` tells you whether the crate has been tested with the release a portal runs.

## Testing Your Code

With the `scripted` feature, you can test your code without a portal. Write down the calls you expect and what the portal should answer, then give that script to the client as its transport:

```rust
use ckan::{
    client::Client,
    http::{ActionErrorKind, ApiEndpoint, operation::PackageShow},
    scripted::{Answer, Expectation, Script},
};

#[tokio::test]
async fn a_missing_dataset_is_reported() -> anyhow::Result<()> {
    let site = ApiEndpoint::builder().base_url("https://data.example.org".parse()?).build()?;
    let show = PackageShow::builder("air-quality-2025").build();
    let script = Script::builder()
        .endpoint(site.clone())
        .expectation(Expectation::of(&show).answer(Answer::error(ActionErrorKind::NotFound, "Not found")))
        .build()?;

    let client = Client::builder().base_url(site.base_url().clone()).transport(&script).build()?;
    let error = client.datasets().show("air-quality-2025").send().await.unwrap_err();
    assert_eq!(error.kind(), Some(&ActionErrorKind::NotFound));
    script.verify()?;
    Ok(())
}
```

## Features

| Feature | Default | Enables |
|---|---|---|
| `http` | yes | The client and the Action API over HTTP, without a transport |
| `reqwest` | yes | A transport built on `reqwest`, without TLS |
| `rustls` | yes | TLS with rustls |
| `reqwest-http2` | no | HTTP/2 |
| `reqwest-system-proxy` | no | The system's proxy settings |
| `native-tls` | no | TLS with the platform's own library |
| `scripted` | no | A scripted site to test your code against |
| `scripted-server` | no | The scripted site on a real socket, using `hyper` and `tokio` |

If you'd rather use the platform's TLS than rustls, set `default-features = false` and enable `reqwest` and `native-tls`.

If you call a CKAN container directly, you may run into `connection closed before message completed`. The server in the CKAN images closes the connection after each answer without saying so, and the next call can then fail. A proxy in front of the portal usually hides this. Without one, turn off connection reuse by building the transport with `ReqwestTransport::try_new(reqwest::Client::builder().pool_max_idle_per_host(0))`.

For the browser (`wasm32-unknown-unknown`), set `default-features = false`, enable `http`, and write your own transport. The documentation of `Transport` explains how. The `reqwest` feature doesn't compile there.

`ckan` needs Rust 1.89 or later. Raising that is a minor release, never a patch release.

## Documentation

The API reference is on [docs.rs](https://docs.rs/ckan). Each operation names the CKAN action it calls and says what it needs from the portal.

## Community

Found a bug, or missing something? Open an [issue](https://github.com/mskvarc/ckan/issues), or ask in [discussions](https://github.com/mskvarc/ckan/discussions) if you have a question. Please report a vulnerability privately, as the [security policy](SECURITY.md) describes. If you'd like to work on the crate yourself, [Contributing](CONTRIBUTING.md) explains how. Everyone taking part follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Licence

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE.md) or the [MIT licence](LICENSE-MIT.md), at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
