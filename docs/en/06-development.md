# Development

## Toolchain

- Rust 1.97.0 (edition 2024).
- Standard `cargo` commands; no external build tools or dependencies.
- The crate must remain pure `std`, without IO, network access or unsafe code.

## Repository layout

```text
reviewers/
├── .github/
│   ├── dependabot.yml
│   ├── ISSUE_TEMPLATE/
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── CHANGELOG.md
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
├── SECURITY.md
├── docs/
│   ├── README.md
│   ├── en/
│   └── es/
├── examples/
│   ├── markdown_slugs.rs
│   └── validate_file.rs
├── scripts/
│   └── ci.sh
├── tests/
│   └── robustness.rs
└── src/
    ├── changelog.rs
    ├── counts.rs
    ├── editorconfig.rs
    ├── hygiene.rs
    ├── imports.rs
    ├── lib.rs
    ├── platform/
    │   ├── mod.rs
    │   ├── unix/mod.rs
    │   └── windows/mod.rs
    └── formats/
        ├── mod.rs
        ├── links.rs
        ├── util.rs
        ├── md/
        ├── env/
        └── <format>/mod.rs
```

- Host path conventions (directory separators used when resolving import
  specifiers) live under `src/platform/<os>/`; `platform/mod.rs` selects the
  backend for the target OS (`unix/` for Linux, macOS and other Unix targets;
  `windows/` for Windows). Validators and text helpers stay OS-independent.

## Local checks

Run the local validation script before opening a pull request or tagging a
release:

```bash
bash scripts/ci.sh
```

It runs format, Clippy, tests, package verification, the dependency-free check
and the RustSec audit when `cargo-audit` is installed. The individual commands
are:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo package --locked --allow-dirty
```

For the security gate used in CI, install and run the RustSec audit tool:

```bash
cargo install --locked cargo-audit
cargo audit
```

`cargo test --locked` includes `tests/robustness.rs`, a deterministic
robustness/security regression test that runs every validator and pure helper
over adversarial strings and pseudo-random UTF-8 input and asserts that none
panic.

While working tree changes are not committed, `cargo package --allow-dirty`
performs the packaging and verification build without requiring a clean git
state. The CI workflow runs the locked variants on a clean checkout.

Additional useful commands:

```bash
cargo test --doc
cargo build --examples
cargo run --example validate_file -- README.md
cargo run --example markdown_slugs
cargo doc --no-deps --open
```

## Continuous integration

`.github/workflows/ci.yml` runs for pull requests targeting `dev` or `main`
and for pushes to `main`:

- `fmt`, `clippy`, `test` and `package` with the pinned MSRV toolchain on
  Ubuntu.
- `test --locked` on Ubuntu, macOS and Windows with the MSRV toolchain
  (including the deterministic robustness test).
- `test --locked` on stable Rust on Linux.

`.github/workflows/security.yml` runs for pull requests targeting `dev` or
`main` and for pushes to `main`; it verifies that the crate remains
dependency-free and runs `cargo audit` against the RustSec advisory database.
Both badges in the README track `main`. The publish workflow stays manual
(`workflow_dispatch`).

Dependabot is configured for Cargo and GitHub Actions updates.

## Adding or changing a format

1. Create or edit `src/formats/<format>/mod.rs` with a `pub fn validate(text:
   &str) -> Vec<String>` entry point and unit tests in `#[cfg(test)]`.
2. Register the module in `src/formats/mod.rs` and add a variant to
   `DocFormat`.
3. Update all format metadata:
   - `DocFormat::ALL`, keeping the detection order correct.
   - `DocFormat::as_str`.
   - `DocFormat::extensions`.
   - `special_filename` when well-known filenames apply.
   - `parse_format` aliases.
   - The `validate` dispatch arm.
4. Add tests for detection, parsing and validation. Update the existing
   detection tests if extensions or filenames changed.
5. Update both language versions of the format reference and, when needed, the
   API reference.
6. Update `CHANGELOG.md` under `Unreleased`.

## Validator conventions

- Never panic on malformed input; return an error string instead.
- Report line numbers as 1-based values when possible.
- Keep messages in English and make them specific enough to act on.
- Preserve the existing error style of the format: first-error parsers return
  a single prefixed error, while structural scanners collect errors.
- Do not add external crates, file reads, environment lookups or unsafe code.
- Keep validators independent; shared helpers belong in `src/formats/util.rs`
  or in the `md` module when part of the public API.

## Documentation conventions

- English documentation lives in `docs/en/` and Spanish documentation in
  `docs/es/`.
- Corresponding files should stay aligned in structure and content.
- Update `docs/README.md` and the root `README.md` when adding or renaming
  pages.
- Code samples should use only `std` and the public API of this crate.

## Release process

1. Update the version in `Cargo.toml` and move the relevant `CHANGELOG.md`
   entries from `Unreleased` to the new version with the release date.
2. Run all local checks, including `cargo package`.
3. Commit the release changes and create a `vX.Y.Z` tag on `main`.
4. Configure the repository secret `CARGO_REGISTRY_TOKEN` with a crates.io
   token that has publish permission for `reviewers`.
5. Run the `Publish to crates.io` workflow from `main` with the tag as input.
   The workflow verifies that the tag points at the main commit, matches the
   `Cargo.toml` version, runs the locked tests, packages and publishes with
   `cargo publish --locked`.
6. Verify the new version and documentation on crates.io and docs.rs.

Manual publishing is also possible with a local login:

```bash
cargo login
cargo publish --locked
```

Only publish from a tagged commit that matches the crate version and has
passing CI. The changelog, README and both documentation languages should be
updated before publishing.

## Repository policies

- `CONTRIBUTING.md` describes contribution and review expectations.
- `CODE_OF_CONDUCT.md` defines community behavior expectations.
- `SECURITY.md` explains private vulnerability reporting and the threat model.
- `.github/ISSUE_TEMPLATE/` contains bug report and feature request forms.
- `.github/pull_request_template.md` lists the verification checklist.
