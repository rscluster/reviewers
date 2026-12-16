# Installation

## Requirements

- Rust 1.97.0 or newer.
- Edition 2024 support (included in Rust 1.85 and newer; the crate MSRV is
  pinned to 1.97.0).
- A standard library target. The crate currently requires `std`; `no_std` is
  not supported.

There are no system libraries, C toolchains or runtime services to install. The
crate has no external dependencies.

## Adding the dependency

With Cargo:

```bash
cargo add reviewers
```

Or edit `Cargo.toml` directly:

```toml
[dependencies]
reviewers = "0.1.0"
```

The crate exposes a library only; there is no binary target and no feature
flag to configure.

## Verifying the installation

Create a small program or test that calls the public API:

```rust
use reviewers::{DocFormat, parse_format, validate};

fn main() {
    let format = parse_format("md").expect("md is a known format");
    assert_eq!(format, DocFormat::Markdown);

    let errors = validate(format, "# Title\n\nHello.\n");
    assert!(errors.is_empty());
}
```

Run it with `cargo run` or place it in a test.

## Local documentation

Generate and open the rustdoc API pages for the installed crate version:

```bash
cargo doc --no-deps --open
```

The published API reference is available at <https://docs.rs/reviewers>.

## Minimum supported Rust version

The MSRV is 1.97.0. It is declared in `Cargo.toml` as `rust-version = "1.97.0"`
and exercised by the continuous integration workflow. Raising the MSRV is
considered a minor change and is noted in the changelog.

## Upgrading

Follow semantic versioning:

- Patch releases (`0.1.x`) fix validation bugs and false positives or false
  negatives without changing the public API.
- Minor releases (`0.x.0`) add formats, aliases or API items in a backwards
  compatible way while the crate is below 1.0.
- Breaking API changes are reserved for major releases once the crate reaches
  `1.0.0`, or clearly documented in the changelog before that point.
