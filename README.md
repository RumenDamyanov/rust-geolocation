# rumenx-geolocation

[![CI](https://github.com/RumenDamyanov/rust-geolocation/actions/workflows/ci.yml/badge.svg)](https://github.com/RumenDamyanov/rust-geolocation/actions/workflows/ci.yml)
[![CodeQL](https://github.com/RumenDamyanov/rust-geolocation/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/RumenDamyanov/rust-geolocation/actions/workflows/github-code-scanning/codeql)
[![Dependabot](https://github.com/RumenDamyanov/rust-geolocation/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/RumenDamyanov/rust-geolocation/actions/workflows/dependabot/dependabot-updates)
[![codecov](https://codecov.io/gh/RumenDamyanov/rust-geolocation/branch/master/graph/badge.svg)](https://codecov.io/gh/RumenDamyanov/rust-geolocation)
[![crates.io](https://img.shields.io/crates/v/rumenx-geolocation.svg)](https://crates.io/crates/rumenx-geolocation)
[![docs.rs](https://docs.rs/rumenx-geolocation/badge.svg)](https://docs.rs/rumenx-geolocation)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

`rumenx-geolocation` reads a visitor from headers you already have. Country comes from Cloudflare's `CF-IPCountry`. The connecting address comes from `CF-Connecting-IP`. It also sorts `Accept-Language`, picks a site language from a map you supply, and classifies a user agent into a small set of browsers and devices.

It does not geocode an IP address. It does not know a city, region, or coordinates. It does not open a socket or depend on a web framework.

This is a beta. The crate targets Rust 1.85. Guides live in the [project wiki](https://github.com/RumenDamyanov/rust-geolocation/wiki).

## Geolocation family

- [php-geolocation](https://github.com/RumenDamyanov/php-geolocation) — PHP 8.3+
- [go-geolocation](https://github.com/RumenDamyanov/go-geolocation) — Go module, with net/http, Gin, Echo, and Fiber adapters
- [rust-geolocation](https://github.com/RumenDamyanov/rust-geolocation) — this crate

## Rust crates

These crates are separate. Each one has its own API.

- [rust-sitemap](https://github.com/RumenDamyanov/rust-sitemap) — XML, text, HTML, and Google News sitemaps
- [rust-feed](https://github.com/RumenDamyanov/rust-feed) — RSS 2.0, Atom 1.0, and JSON Feed 1.1
- [rust-calendar](https://github.com/RumenDamyanov/rust-calendar) — iCalendar events
- [rust-vcard](https://github.com/RumenDamyanov/rust-vcard) — vCard 3.0 and 4.0
- [rust-seo](https://github.com/RumenDamyanov/rust-seo) — meta tags, JSON-LD, and a deterministic score
- [rust-chatbot](https://github.com/RumenDamyanov/rust-chatbot) — conversation state and a model trait

## Differences from the other geolocation packages

- `0.1.0-beta.1` is a prerelease. `cargo add rumenx-geolocation` will not select it. Pin the beta version below.
- You pass header strings. There is no request type and no middleware.
- The IP is `CF-Connecting-IP` only. `X-Forwarded-For` is ignored.
- Cloudflare's `XX` and `T1` values mean no country. A country code must be two letters.
- The language map belongs to the application. The Go package ships a built-in country table.
- Browser and device detection is a short list of tokens. The Go package uses a full user-agent library.
- There is no `LookupIP`. Passing an address does not produce a country.

## Install

```toml
[dependencies]
rumenx-geolocation = "0.1.0-beta.1"
```

## A visitor

```rust
use rumenx_geolocation::{Headers, LanguageMap, Visitor};

let visitor = Visitor::from_headers(Headers {
    country: Some("CA"),
    connecting_ip: Some("203.0.113.8"),
    accept_language: Some("fr-CA,en;q=0.8"),
    user_agent: Some("Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)"),
    host: Some("example.com"),
    ..Headers::default()
});

let mut languages = LanguageMap::new();
languages
    .insert("CA", vec!["en".into(), "fr".into()])
    .unwrap();
let choice = languages.choose("CA", &visitor.languages, &["en", "fr"]);
```

`choice` is `Some("fr")` because the first browser language is French and the site offers it.

## Development

```bash
make quality
make coverage
```

`make quality` checks formatting, runs Clippy with warnings denied, and runs the tests. Coverage uses `cargo-tarpaulin`. `make audit` uses `cargo-audit`.

Publishing happens from a GitHub Release. The tag is `v0.1.0-beta.1` or `0.1.0-beta.1`, and the version after an optional `v` must match `Cargo.toml`. A bare tag push does not publish the crate. If the release was saved as a pre-release and the workflow did not start, open Actions, choose **Publish to crates.io**, run it from branch `master`, and enter that tag.

## License

MIT. See [LICENSE.md](LICENSE.md).
