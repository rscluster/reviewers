# Contributing to reviewers

Thanks for taking the time to improve `reviewers`.

## Development setup

- Rust 1.97.0 or newer (edition 2024).
- No external dependencies are allowed: the crate is pure `std`, performs no IO
  or network access and uses `#![forbid(unsafe_code)]`.

Run the local validation before pushing:

```bash
bash scripts/ci.sh
```

It runs the same checks as the pull request workflows (format, Clippy, tests,
package verification, the dependency-free check and the RustSec audit when
`cargo-audit` is installed). The individual commands are:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo package --locked --allow-dirty
cargo install --locked cargo-audit
cargo audit
```

`cargo package --locked` is used by CI on a clean checkout.
`cargo test --locked` also runs `tests/robustness.rs`, which exercises every
validator and helper with adversarial and deterministic pseudo-random UTF-8
input and asserts that none of them panic.

## Making changes

1. Keep validators deterministic, panic-free and free of side effects.
2. Return human-readable errors using the conventions already used by the
   format module (line-prefixed messages, format prefixes for first-error
   parsers, or path-prefixed messages for structured specifications).
3. Add tests next to the validator in a `#[cfg(test)]` module. Include both a
   valid document and each new failure mode.
4. When adding or changing a format, update:
   - `DocFormat`, `DocFormat::ALL`, `as_str`, `extensions` and
     `special_filename` in `src/formats/mod.rs`.
   - `parse_format` aliases and the `validate` dispatch.
   - Detection tests in `src/formats/mod.rs` if extensions or filenames change.
   - Both language versions of the format reference in `docs/en/` and
     `docs/es/`.
5. Update `CHANGELOG.md` under `Unreleased`.

## Documentation

Documentation is bilingual. English files live under `docs/en/` and Spanish
files under `docs/es/`; keep corresponding files and sections aligned. Update
`docs/README.md` if you add or rename a page.

## Pull requests

- Describe the problem, the behavior change and the formats affected.
- List the commands you ran to verify the change.
- Keep changes focused; avoid unrelated refactoring in the same pull request.
- Confirm that documentation and changelog entries are included when relevant.

By contributing, you agree that your contributions are licensed under
GPL-3.0-only, the same license as this project.
