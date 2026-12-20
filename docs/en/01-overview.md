# Overview

`reviewers` is a Rust library for checking the health of documents and text
formats. It is born from the need to detect internal flaws in documentation and
configuration files without running heavyweight toolchains or external
programs.

The crate is a pure `std` library:

- It has no external dependencies.
- It performs no filesystem, process or network access.
- It forbids unsafe code with `#![forbid(unsafe_code)]`.
- It is stateless: callers pass text (and a format when validating) and receive
  error messages or structured results.

## What it validates

The crate ships 38 format validators grouped as follows:

| Group | Formats |
| --- | --- |
| API and schema contracts | OpenAPI, AsyncAPI, JSON Schema |
| JSON family | JSON, JSONC, JSON5, JSON Lines |
| Config and data | TOML, YAML, INI, Java properties, dotenv, CSV, TSV, HCL, KDL, RON |
| Markup and web | XML, SVG, HTML, CSS |
| Documents | Markdown, reStructuredText, AsciiDoc, Org, TeX, Typst, plain text |
| Build, media and localization | gettext PO, BibTeX, Dockerfile, unified diff, SRT, WebVTT, iCalendar |
| Query and schema languages | GraphQL, SQL, Protocol Buffers |

Each validator focuses on structural, lexical or cross-reference problems that
are useful during authoring and review: duplicate keys and fields, unbalanced
delimiters, missing required sections, unresolved local references, malformed
hunks, invalid subtitle timings and similar document-level defects.

## Line classification

`counts::count(text, syntax)` is a pure text helper that classifies every line
as code, comment or blank. The caller supplies the comment tokens through
`CommentSyntax` (line comments, an optional block pair and nesting); the crate
ships no language list and performs no IO. String literals delimited by `'`,
`"` or backtick are skipped so comment markers inside strings are ignored.
Common syntaxes are available as presets on `CommentSyntax` (`C_STYLE`,
`C_NESTED`, `SLASH`, `HASH`, `DASH`, `HTML`, `PHP`, `LUA`, `HASKELL`, `CMAKE`).

## File hygiene and env keys

Besides format validators, the crate exposes two pure helpers built on the
same no-IO model:

- `hygiene` reports a leading UTF-8 BOM, CRLF line endings, trailing spaces or
  tabs, a missing final newline and lines longer than an optional character
  limit as `Issue` values (`line`, `kind`, `message`). Use `check` for raw
  text, `check_file` for one named document (`FileReport`), or `check_files`
  for a batch of `(path, text)` pairs (`Summary` with counts, per-file
  `results` and invalid-file iteration). `DEFAULT_MAX_LINE_LENGTH` is 120.
- `formats::env::entries(text)` and `formats::env::keys(text)` extract
  dotenv assignments and unique keys in first-seen order without exposing
  values, skipping comments, invalid lines and multi-line quoted values.

## Design principles

- **Pure functions over text.** Nothing is read from disk; the caller owns IO.
  This makes the crate usable in editors, web services, build scripts and
  tests.
- **Zero dependencies.** The library builds with the Rust standard library
  only.
- **Fast, lightweight checks.** Validators implement focused parsers or
  scanners instead of complete language front ends.
- **Human-readable diagnostics.** Every error is a plain `String` with a line
  number or a logical path when available.
- **Stable detection metadata.** Formats expose canonical names, extensions,
  path matching and name aliases.

## What it does not do

`reviewers` is a linter, not a compiler, renderer or full grammar validator.

- It does not render, compile or execute documents.
- It does not resolve external references, imports, includes or linked files.
  Local `$ref` pointers in OpenAPI, AsyncAPI and JSON Schema are checked for
  existence inside the same document; external references are ignored.
- It does not implement every corner of the referenced standards. Each format
  uses a pragmatic subset documented in the
  [format reference](05-formats.md).
- It does not provide automatic fixes or structured spans. Errors are strings,
  and some formats report only the first parse error while others accumulate
  multiple structural errors.
- It does not sanitize input or make untrusted content safe to render. Use a
  dedicated parser or sanitizer when loading untrusted documents.
- Error messages are written in English.

## Entry points

| Item | Purpose |
| --- | --- |
| `DocFormat` | Enum of all supported formats with detection metadata |
| `parse_format` | Maps a format name or alias to a `DocFormat` |
| `detect_format` | Infers a format from a file path |
| `validate` | Validates document text for a chosen format |
| `validate_diagnostics` | Returns `Diagnostic` entries with parsed line numbers |
| `validate_instance` | Validates a JSON document against a JSON Schema subset |
| `InstanceError` | Reports whether a schema or instance failed to parse |
| `counts::count` | Classifies lines as code, comment or blank |
| `Counts` | Code, comment and blank line counts |
| `CommentSyntax` | Line and block comment tokens for `count` |
| `formats::links::extract` | Extracts links from supported document formats |
| `formats::links::anchors` | Collects same-file anchors for a supported format |
| `formats::links::supports_anchors` | Reports whether a format defines anchors |
| `formats::links::is_external` | Classifies external URL schemes |
| `formats::links::split_anchor` | Splits a target into path and optional anchor |
| `imports::extract` / `resolve` | Extracts JS/TS imports and resolves relative paths |
| `Import` / `ImportKind` | Import location, specifier and kind |
| `formats::md::Heading` | Heading level, title and unique slug |
| `formats::md::headings` | Builds an ordered Markdown heading outline |
| `formats::md::slugify` | Builds a URL-friendly slug from a heading title |
| `formats::md::heading_slugs` | Collects unique heading anchors from Markdown |
| `formats::md::toc` / `render_toc` | Renders a Markdown table of contents |
| `changelog::validate` / `notes` | Validates a changelog or extracts a version section |
| `editorconfig::validate` / `matches` | Validates `.editorconfig` files and matches globs |
| `semver::parse` / `is_valid` / `Version` | Parses and compares SemVer 2.0.0 versions |
| `hygiene::check` / `check_file` / `check_files` | Checks text, one named document or a named-document batch |
| `hygiene::FileReport` / `Summary` | Per-document issues and aggregated file counts |
| `formats::env::entries` / `keys` | Extracts dotenv assignments and unique keys without values |

## Error model

`validate` always returns `Vec<String>`. An empty vector means no problems
were found. Non-empty vectors contain one or more messages. Depending on the
format, the messages follow one of these styles:

- `PREFIX: line N: message` for first-error parsers such as JSON, TOML, YAML,
  HCL, KDL, GraphQL, SQL, Protocol Buffers, CSS, XML, BibTeX and RON.
- `line N: message` for multi-error scanners such as Markdown, reStructuredText,
  AsciiDoc, Org, TeX, Typst, plain text, INI, properties, dotenv, CSV, TSV,
  HTML, SVG structural errors, Dockerfile, unified diff, SRT, WebVTT and
  iCalendar.
- `OpenAPI: ...`, `AsyncAPI: ...` or `JSON Schema: path: ...` for structured
  specification checks, including logical paths such as `#/paths/...`.

See the [API reference](04-api.md) for the complete conventions.

## Project layout

```text
reviewers/
├── Cargo.toml
├── LICENSE
├── README.md
├── examples/
│   ├── markdown_slugs.rs
│   └── validate_file.rs
├── src/
│   ├── lib.rs
│   ├── changelog.rs
│   ├── editorconfig.rs
│   ├── hygiene.rs
│   ├── imports.rs
│   ├── semver.rs
│   ├── platform/
│   │   ├── mod.rs
│   │   ├── unix/mod.rs
│   │   └── windows/mod.rs
│   └── formats/
│       ├── mod.rs
│       ├── links.rs
│       ├── util.rs
│       ├── md/
│       │   ├── mod.rs
│       │   └── slug.rs
│       ├── jsonschema/
│       │   ├── mod.rs
│       │   └── instance.rs
│       └── <format>/mod.rs
└── docs/
    ├── README.md
    ├── en/
    └── es/
```

`src/formats/mod.rs` owns `DocFormat`, path matching, `parse_format`,
`detect_format` and the `validate` dispatch. Each format lives in its own
module under `src/formats/`. The `links`, `md` and `env` modules are public so
callers can use link extraction, Markdown and dotenv key helpers directly;
JSON Schema instance validation is re-exported at the crate root; `changelog`,
`editorconfig`, `hygiene`, `imports` and `semver` are public top-level modules.
`src/platform/<os>/` holds the host directory-separator rules used by
`imports::resolve` (`unix/` for Linux, macOS and other Unix targets, `windows/`
for Windows); validators and text helpers stay OS-independent.

## Documentation map

- [Installation](02-installation.md): requirements and adding the dependency.
- [Usage](03-usage.md): practical workflows and examples.
- [API reference](04-api.md): types, functions and error conventions.
- [Format reference](05-formats.md): per-format detection and validation rules.
- [Development](06-development.md): local checks, repository layout and
  releases.
