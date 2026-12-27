# Contributing to ckan

Thank you for helping improve `ckan`. This guide explains how to report a problem, set up the project, and get a change merged.

By taking part you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md). If you've found a security issue, follow the [security policy](SECURITY.md) and don't open a public issue.

## Project Principles

Every review comes back to these, so read them before you write code.

- **CKAN decides.** Every action, argument and answer follows the CKAN source at the release's tag, and what a site running that release answers. If you change how the crate calls CKAN, name the action and the release that justify it.
- **Several releases, one client.** The crate covers CKAN 2.10, 2.11 and 2.12 with one set of types. No type, module or feature has a release in its name.
- **No call a site misreads.** An operation states what it needs, and we don't send a call to an older site that would misread it.
- **Answers are recorded, not invented.** A test of an answer reads what a site of that release really answered.
- **The public API is a contract.** Every public item is a SemVer commitment. What a client sends and what a site returns are different types.
- **Transport is optional.** The data model and the query languages compile without an HTTP client or an async runtime.
- **No panics a caller can reach, no global state, no `unsafe`.**

## Reporting a Bug

Open an issue with:

- the crate version and the Cargo features you enabled
- the site's CKAN release and plugins, from `status_show`
- a minimal code sample that reproduces the problem
- what you expected and what happened

Remove tokens and private data first.

## Proposing a Change

For a bug fix or a documentation fix, open a pull request directly.

For new functionality, a new public item, a new dependency or a breaking change, open an issue first, so we can agree on the design before you write the code.

## Setting Up

The toolchain is pinned in `rust-toolchain.toml`, and `rustup` installs it on first use. Formatting and the docs.rs build of the docs run on a pinned nightly, because `rustfmt.toml` uses unstable import options and docs.rs builds with `--cfg docsrs`. The MSRV check needs Rust 1.89.0, the `rust-version` in `Cargo.toml`, and the browser check needs the `wasm32-unknown-unknown` target. The other checks need the tools on the last line.

```sh
rustup toolchain install nightly-2026-09-25 --profile minimal --component rustfmt
rustup toolchain install 1.89.0 --profile minimal
rustup target add wasm32-unknown-unknown
cargo install --locked taplo-cli cargo-deny cargo-machete cargo-hack
```

If you move to a newer nightly, change it here and in `NIGHTLY` in every workflow that names it.

The live tests need Docker, and their scripts need Python 3.11 or later, without any packages.

## Before You Open a Pull Request

Each check below runs in CI and has to pass without warnings.

| Check | Command |
| --- | --- |
| Format | `cargo +nightly-2026-09-25 fmt --all --check` |
| TOML format | `taplo fmt --check` |
| Clippy | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` |
| Clippy per feature | `cargo clippy --workspace --all-targets --no-default-features --features "<name>" --locked -- -D warnings`, once with no feature and once for each feature |
| Features together | `cargo hack check --feature-powerset --depth 2 --locked` |
| Browser | `cargo check --no-default-features --features http --target wasm32-unknown-unknown --locked` |
| MSRV | `cargo +1.89.0 check --locked`, once with `--no-default-features` and once with `--all-features` |
| Tests | `cargo test --workspace --all-features --locked` |
| Rustdoc | `RUSTDOCFLAGS="-D warnings --cfg docsrs" cargo +nightly-2026-09-25 doc --workspace --no-deps --all-features --locked`, and `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --no-default-features --features "<name>" --locked`, once with no feature and once for each feature |
| Licences, advisories, bans and sources | `cargo deny check` |
| Unused dependencies | `cargo machete --with-metadata` |

The lint levels in `Cargo.toml`, `clippy.toml`, `rustfmt.toml`, `.taplo.toml` and `deny.toml` are project policy. Fix the code, not the lint: don't lower a level or add `#[allow(...)]` or `#[expect(...)]`. If you think a lint is wrong for one specific case, say why in the pull request.

## Tests

- Every module has tests, serde code and builders included.
- Every operation has a test of the exact request it sends: path, headers and body.
- Every operation reads its recorded answer from each release that has the action. `tests/live/record.py` writes the answers under `tests/fixtures/`, never a person.
- Every operation has a live test, and so does each of its arguments. The one exception is the lifetime of an API token, which needs a plugin that the test sites can't have. Live tests are `#[ignore]`d, so a plain `cargo test` doesn't need a site.
- Every action has an operation, or a reason in `tests/surface/excluded.toml` why it has none. `cargo test` fails otherwise.
- Every rejection a builder promises has a test. A rejection at compile time is a `compile_fail` example in the item's documentation.

### Live Tests

The live tests call throwaway CKAN sites, one for each supported release. The sites need about 4 GB of memory, and listen on the loopback address only.

```sh
bash tests/live/sites.sh up
cargo test --all-features --test live -- --ignored
bash tests/live/sites.sh down
```

To use only some releases, set `CKAN_LIVE_RELEASES` for all three commands, for example to `2.12`.

`python3 tests/live/record.py` records the answers again. Start fresh sites before you do that, and don't run the live tests at the same time.

### Adding a CKAN Release

1. Add the release to `tests/releases.toml`. The action lists, the test sites and the CI jobs follow from it.
2. Generate its action list with `python3 -I tests/surface/generate.py`, and move `FIRST_UNTESTED` in `src/http/site_profile.rs`.
3. Start the sites and record the answers. Look at every answer the recorder didn't expect, because that's where the release differs.
4. Work through what `cargo test --all-features --test releases` reports.
5. Before you write what a new argument needs, send it to the older sites and look at the record afterwards, not only at the status. A site that ignores an argument misreads the call.

## Dependencies

- Before you write new functionality, look for a well-maintained crate that already does it.
- Everyone who builds on this crate pays for its dependencies. Prefer small dependency trees, and put a heavy dependency behind a Cargo feature. When a dependency's default features pull in something the crate doesn't use, set `default-features = false` and list only the features it needs. Leave the defaults on when they are just `std`.
- Declare full versions (`1.2.3`, never `1` or `1.2`) and no range operators. Keep every dependency table in alphabetical order.
- Name a feature in kebab-case after what it enables, and enable optional dependencies with `dep:`.
- `Cargo.lock` is committed, and CI builds with `--locked`.

## Commits

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), written in lowercase. The types are `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `style`, `build`, `ci` and `chore`. Mark a breaking change with `!`, as in `feat(model)!: rename the dataset draft`.

`git-cliff` generates the changelog from the commit messages, and leaves out a commit that doesn't follow the format. Before a release, we generate it again for the new version with `git cliff --tag v1.0.0 -o CHANGELOG.md` and commit it. The release workflow refuses a tag whose changelog isn't the generated one.

## Pull Requests

- Keep a pull request to one concern.
- If you change an API, update every caller in the same pull request, and keep nothing around for compatibility.

## Licence

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed under the [Apache License, Version 2.0](LICENSE-APACHE.md) and the [MIT licence](LICENSE-MIT.md), without any additional terms or conditions.
