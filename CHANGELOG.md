# Changelog

All notable changes to this project are documented in this file.

## [0.1.3] - 2026-12-22

### Fixed

- `imports::resolve` now treats targets ending in `/` or `\` as directory
  targets on Windows too, so extension candidates are no longer appended to a
  trailing directory separator.
- Simplified two boolean expressions in the OpenAPI and Typst validators so
  Clippy passes with warnings denied; behavior is unchanged.

### Changed

- Host path separator rules used by import resolution live under
  `src/platform/{windows,unix}/`.

## [0.1.2] - 2026-12-18

### Added

- JavaScript and TypeScript import helpers under `imports`: `extract` returns
  `Import` entries (`line`, `specifier`, `kind`) for static imports, re-exports,
  `require()` and dynamic `import()`, skipping comments, strings and member
  accesses; `is_supported`, `is_relative`, `is_external` and `resolve` classify
  specifiers and resolve relative/absolute paths through a caller-supplied
  existence closure without filesystem access.
- Generic code and comment line counting under `counts`: `count(text, syntax)`
  returns `Counts` (`code`, `comments`, `blank`) for caller-provided comment
  tokens described by `CommentSyntax` (line tokens, optional block pair and
  nesting). Strings delimited by `'`, `"` or backtick are skipped, and the
  helper performs no IO and carries no language list. Common syntax presets are
  exposed as `CommentSyntax::{C_STYLE, C_NESTED, SLASH, HASH, DASH, HTML, PHP,
  LUA, HASKELL, CMAKE}`.
- Semantic Versioning parsing under `semver`: `parse`, `is_valid`, `Version`
  and `Version::compare` implement SemVer 2.0.0 validation and precedence with
  an optional leading `v`.
- Markdown table of contents helpers `formats::md::toc` and `render_toc`.
- Changelog section extraction with `changelog::notes(text, version)`.
- EditorConfig glob matching with `editorconfig::matches` and
  `editorconfig::glob_matches` (`*`, `**`, `?`, character classes and brace
  alternatives).
- File-oriented plain-text hygiene checks under `hygiene`: `check(text, Options)`
  returns a `Report` of `Issue` entries (`line`, `kind`, `message`) for a
  leading UTF-8 BOM, CRLF line endings (unless `allow_crlf` is set), trailing
  spaces or tabs, a missing final newline and lines longer than an optional
  character limit. `check_file(path, text, Options)` returns a named
  `FileReport` and `check_files(files, Options)` aggregates an iterator of
  `(path, text)` pairs into a `Summary` with `files`, per-file `results`,
  `is_valid()`, `invalid_files()`, `issue_count()` and an `invalid()` iterator.
  `DEFAULT_MAX_LINE_LENGTH` is 120. `IssueKind::as_str` returns stable
  identifiers (`bom`, `crlf`, `trailing-whitespace`, `missing-final-newline`,
  `long-line`). The helpers remain pure and perform no IO.
- Dotenv key helpers under `formats::env`: `entries(text)` returns `Entry`
  entries (`line`, `key`) and `keys(text)` returns unique keys in first-seen
  order, ignoring comments, invalid lines and multi-line quoted values without
  exposing values.

### Fixed

- Cross-platform import specifier classification: `imports::is_external` and
  `imports::resolve` now recognize `/...`, `\...` and Windows drive-prefixed
  specifiers as absolute on every platform, fixing the Windows CI failure in
  the `imports` specifier test.

## [0.1.1] - 2026-12-17

### Added

- Pure link extraction helpers under `formats::links`: `Link`, `extract`,
  `anchors`, `is_external`, `split_anchor` and `supports_anchors` for Markdown,
  HTML, CSS, SVG, XML, reStructuredText, AsciiDoc, Org, TeX, Typst, BibTeX,
  Protocol Buffers, JSON/YAML `$ref` documents and iCalendar. No filesystem or
  network access is performed.
- Markdown outline helpers under `formats::md`: `Heading` and `headings` return
  heading level, title and unique slug; `heading_slugs` builds on them.
- JSON Schema instance validation: `validate_instance` and `InstanceError`
  validate a strict JSON document against a JSON or YAML schema subset and
  report path-prefixed errors (`$`, `$.key`, `$[index]`).
- Keep a Changelog validation under `changelog`: `validate` returns a `Report`
  with parsed `Version` entries and errors.
- Structured diagnostics: `Diagnostic` (`line` and `message`) and
  `validate_diagnostics(format, text)`, which pairs each error from `validate`
  with its parsed 1-based line when present.
- EditorConfig semantic validation under `editorconfig`: `validate` returns a
  `Report` with the section count and errors for structure, `root = true` and
  common property values.
- Deterministic robustness/security test in `tests/robustness.rs` running all
  validators and pure helpers over adversarial and pseudo-random UTF-8 input
  to assert that they never panic.
- Security workflow (`security.yml`) that verifies the crate remains
  dependency-free and runs `cargo audit` against the RustSec advisory database;
  both CI and Security workflows run for pull requests targeting `dev` or
  `main` and for pushes to `main`, and the README shows a Security badge.
- `scripts/ci.sh` local validation runner (format, Clippy, tests, package
  verification, zero-dependency check and RustSec audit when installed).

### Fixed

- YAML parsing no longer panics when an anchor or tag name contains multibyte
  UTF-8 characters; character offsets were used as byte indices when slicing.

### Changed

- `heading_slugs` and the new `headings` helper now skip YAML front matter and
  track both backtick and tilde fenced code blocks, including longer fences.

## [0.1.0] - 2026-12-16

### Added

- Initial release of `reviewers`, a pure `std` Rust library with no external
  dependencies, no IO, no network access and `#![forbid(unsafe_code)]`.
- Public API: `DocFormat`, `detect_format`, `parse_format` and `validate`,
  plus Markdown helpers `formats::md::slugify` and
  `formats::md::heading_slugs`.
- Validators for 38 formats: OpenAPI, AsyncAPI, JSON Schema, JSON, JSONC,
  JSON5, JSON Lines, TOML, YAML, Markdown, SVG, XML, INI, Java properties,
  dotenv, CSV, TSV, HCL, KDL, GraphQL, SQL, Protocol Buffers, HTML,
  reStructuredText, AsciiDoc, Org, TeX, Typst, plain text, gettext PO,
  BibTeX, unified diff, SRT, WebVTT, iCalendar, CSS, Dockerfile and RON.
- Path-based format detection with special filenames and suffixes such as
  `openapi.yaml`, `asyncapi.yaml`, `*.schema.json`, `Dockerfile`, `Cargo.lock`,
  `.env`, `.editorconfig`, `.gitconfig` and `.npmrc`.
- Bilingual documentation in English and Spanish, repository guides,
  contribution and security policies, issue templates and CI/release
  workflows.
