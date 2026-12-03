# Contributing to rust-geolocation

## Code of Conduct

This project uses the [Contributor Covenant](CODE_OF_CONDUCT.md).

## Setup

Install Rust 1.85 or newer from [rustup.rs](https://rustup.rs/).

```bash
git clone https://github.com/RumenDamyanov/rust-geolocation.git
cd rust-geolocation
make quality
```

`make quality` is the same gate CI runs locally: `cargo fmt --check`, Clippy with `-D warnings`, and `cargo test`.

Coverage:

```bash
cargo install cargo-tarpaulin
make coverage
```

The report is `coverage/tarpaulin-report.html`. New code in `src/` should stay covered. The crate does not make network calls.

## Pull requests

1. Branch from `master`.
2. Keep the change focused.
3. Add tests for the behavior you change.
4. Run `make quality`.
5. Open a pull request against `master`.

Use a conventional commit: `feat`, `fix`, `docs`, `test`, `refactor`, or `chore`. The subject says why the change exists.

## Releases

Do not publish with a bare `cargo publish` from a laptop. Push a GitHub Release whose tag is `vX.Y.Z` or `X.Y.Z`. The version after an optional `v` must equal `version` in `Cargo.toml`. The publish workflow checks formatting, Clippy, and tests, then publishes `rumenx-geolocation`. A pre-release can be published from the Actions tab: run **Publish to crates.io** and enter the existing tag. Run that workflow from branch `master`.

The wiki under `wiki/` is gitignored. Edit `wiki/pages/` and check it with `wiki/scripts/update-wiki.sh`. Publish only after the GitHub wiki repository exists.
