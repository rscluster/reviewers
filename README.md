# reviewers

[![CI](https://github.com/rscluster/reviewers/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/rscluster/reviewers/actions/workflows/ci.yml)
[![Security](https://github.com/rscluster/reviewers/actions/workflows/security.yml/badge.svg?branch=main)](https://github.com/rscluster/reviewers/actions/workflows/security.yml)
[![Crates.io](https://img.shields.io/crates/v/reviewers.svg)](https://crates.io/crates/reviewers)
[![docs.rs](https://docs.rs/reviewers/badge.svg)](https://docs.rs/reviewers)
[![MSRV](https://img.shields.io/badge/MSRV-1.97.0-blue.svg)](https://www.rust-lang.org)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Document health checks for common text, markup, configuration and schema
formats.

`reviewers` is a pure `std` Rust library with no external dependencies, no
filesystem or network access and `#![forbid(unsafe_code)]`. Callers read the
document text and pass it to `validate`; the crate returns human-readable
errors.

## Features

- 38 built-in format validators, from JSON and YAML to Markdown, OpenAPI,
  Dockerfiles, SQL, GraphQL and subtitles.
- Path-based format detection with special handling for well-known filenames
  such as `openapi.yaml`, `Dockerfile`, `Cargo.lock`, `.env`, `.editorconfig`
  and `*.schema.json`.
- Format name parsing with common aliases (`md`, `yml`, `dotenv`, `terraform`,
  `protobuf`, ...).
- Link extraction and classification helpers for Markdown, HTML, CSS, SVG, XML,
  reStructuredText, AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers,
  JSON/YAML `$ref` documents and iCalendar under `reviewers::formats::links`,
  plus `supports_anchors` and Markdown outline/TOC helpers (`Heading`,
  `headings`, `slugify`, `heading_slugs`, `toc`, `render_toc`).
- JavaScript/TypeScript relative import extraction and resolution under
  `reviewers::imports` (`Import`, `ImportKind`, `is_supported`, `extract`,
  `is_relative`, `is_external`, `resolve`), with no filesystem access.
- JSON Schema instance validation with `validate_instance`, accepting JSON or
  YAML schemas and returning path-prefixed errors for a JSON document.
- Generic code and comment line counting (`counts::count`, `Counts`,
  `CommentSyntax`) using caller-provided comment tokens, with no IO or language
  list, plus presets such as `C_STYLE`, `C_NESTED`, `HASH`, `DASH`, `HTML`,
  `PHP`, `LUA`, `HASKELL` and `CMAKE`.
- Semantic Versioning parsing and precedence under `reviewers::semver`
  (`parse`, `is_valid`, `Version::compare`).
- Keep a Changelog validation and section extraction under
  `reviewers::changelog` (`validate`, `notes`), returning parsed versions and
  errors from pure text input.
- Structured validation diagnostics (`Diagnostic`, `validate_diagnostics`) with
  parsed line numbers alongside the existing string messages.
- EditorConfig semantic validation and glob matching under
  `reviewers::editorconfig` (`validate`, `matches`, `glob_matches`).
- File-oriented plain-text hygiene checks under `reviewers::hygiene`
  (`check`, `check_file`, `check_files`, `Options`, `Report`, `FileReport`,
  `Summary`, `Issue`, `IssueKind`, `DEFAULT_MAX_LINE_LENGTH`) for BOM, CRLF,
  trailing whitespace, missing final newline and long lines.
- Dotenv key extraction under `reviewers::formats::env` (`entries`, `Entry`,
  `keys`) without exposing values.
- In-memory, side-effect-free inspection of text.
- Complete bilingual documentation in English and Spanish.

## Installation

```bash
cargo add reviewers
```

Or add it to `Cargo.toml` manually:

```toml
[dependencies]
reviewers = "0.1.2"
```

## Quick start

```rust
use reviewers::{DocFormat, parse_format, validate};

let format = parse_format("md").unwrap();
assert_eq!(format, DocFormat::Markdown);

let errors = validate(format, "# Title\n\nSome **bold** text.\n");
assert!(errors.is_empty());
```

Detect the format from a file path and validate its contents:

```rust
use std::fs;
use std::path::Path;

use reviewers::{detect_format, validate};

fn main() -> Result<(), std::io::Error> {
    let path = Path::new("config.toml");
    if let Some(format) = detect_format(path) {
        let text = fs::read_to_string(path)?;
        for error in validate(format, &text) {
            eprintln!("{}: {error}", path.display());
        }
    }
    Ok(())
}
```

Markdown helpers are available under `reviewers::formats::md`:

```rust
use reviewers::formats::md::{heading_slugs, headings, slugify};

assert_eq!(slugify("Hello, World!"), "hello-world");
assert!(heading_slugs("# Hello\n## Details\n").contains("details"));
let outline = headings("# Hello\n## Details\n");
assert_eq!(outline[1].slug, "details");
```

Validate a JSON document against a JSON Schema subset:

```rust
use reviewers::validate_instance;

let errors = validate_instance(r#"{"type":"object","required":["name"]}"#, "{}").unwrap();
assert!(errors.iter().any(|error| error.contains("missing required property 'name'")));
```

Validate a Keep a Changelog file:

```rust
use reviewers::changelog::validate;

let report = validate("# Changelog\n\n## [Unreleased]\n\n### Added\n\n- item\n");
assert!(report.is_valid());
```

Get structured diagnostics with line numbers:

```rust
use reviewers::{DocFormat, validate_diagnostics};

let diagnostics = validate_diagnostics(DocFormat::Markdown, "# Title\n\n```\n");
assert_eq!(diagnostics[0].line, Some(3));
```

Validate an `.editorconfig` document:

```rust
use reviewers::editorconfig;

let report = editorconfig::validate("root = true\n\n[*]\nindent_style = space\n");
assert!(report.is_valid());
assert_eq!(report.sections, 1);
```

Count code, comment and blank lines with caller-provided comment tokens:

```rust
use reviewers::{CommentSyntax, count};

let counts = count(
    "// c\nlet x = 1; // trailing\n\n",
    CommentSyntax::new(&["//"], Some(("/*", "*/"))),
);
assert_eq!(counts.code, 1);
assert_eq!(counts.comments, 1);
assert_eq!(counts.blank, 1);
```

Link extraction helpers are pure functions under `reviewers::formats::links`:

```rust
use reviewers::DocFormat;
use reviewers::formats::links::{Link, anchors, extract, is_external, split_anchor};

assert!(is_external("https://example.com"));
assert_eq!(split_anchor("guide.md#intro").0, "guide.md");
assert!(anchors(DocFormat::Html, "<div id=\"main\">").contains("main"));
assert_eq!(
    extract(DocFormat::Markdown, "[guide](guide.md)"),
    vec![Link { line: 1, target: "guide.md".to_string() }]
);
assert_eq!(
    extract(DocFormat::Rst, "See `home <index.html>`_.")[0].target,
    "index.html"
);
```

Check text hygiene per document or as a file batch, and extract dotenv keys:

```rust
use reviewers::formats::env::keys;
use reviewers::hygiene;

let options = hygiene::Options {
    max_line_length: Some(hygiene::DEFAULT_MAX_LINE_LENGTH),
    ..hygiene::Options::default()
};
let single = hygiene::check_file("notes.md", "trailing \r\nline\n", options);
assert!(!single.is_valid());

let summary = hygiene::check_files(
    [("a.txt", "clean\n"), ("b.txt", "trailing \n")],
    options,
);
assert_eq!(summary.files, 2);
assert_eq!(summary.invalid_files(), 1);
assert_eq!(summary.issue_count(), 1);

assert_eq!(keys("A=1\nexport B=2\n# C=3\n"), vec!["A", "B"]);
```

## Supported formats

| Group | Formats |
| --- | --- |
| API and schema contracts | `openapi`, `asyncapi`, `jsonschema` |
| JSON family | `json`, `jsonc`, `json5`, `jsonl` |
| Config and data | `toml`, `yaml`, `ini`, `properties`, `env`, `csv`, `tsv`, `hcl`, `kdl`, `ron` |
| Markup and web | `xml`, `svg`, `html`, `css` |
| Documents | `md`, `rst`, `adoc`, `org`, `tex`, `typ`, `text` |
| Build, media and localization | `po`, `bib`, `dockerfile`, `diff`, `srt`, `vtt`, `ics` |
| Query and schema languages | `graphql`, `sql`, `proto` |

Each format has its own page with detection rules, checks and limitations in the
[format reference](https://github.com/rscluster/reviewers/blob/main/docs/en/05-formats.md).

## Documentation

- [Documentation index](https://github.com/rscluster/reviewers/blob/main/docs/README.md)
- English:
  [overview](https://github.com/rscluster/reviewers/blob/main/docs/en/01-overview.md),
  [installation](https://github.com/rscluster/reviewers/blob/main/docs/en/02-installation.md),
  [usage](https://github.com/rscluster/reviewers/blob/main/docs/en/03-usage.md),
  [API reference](https://github.com/rscluster/reviewers/blob/main/docs/en/04-api.md),
  [format reference](https://github.com/rscluster/reviewers/blob/main/docs/en/05-formats.md),
  [development](https://github.com/rscluster/reviewers/blob/main/docs/en/06-development.md)
- Español:
  [visión general](https://github.com/rscluster/reviewers/blob/main/docs/es/01-vision-general.md),
  [instalación](https://github.com/rscluster/reviewers/blob/main/docs/es/02-instalacion.md),
  [uso](https://github.com/rscluster/reviewers/blob/main/docs/es/03-uso.md),
  [referencia de la API](https://github.com/rscluster/reviewers/blob/main/docs/es/04-api.md),
  [referencia de formatos](https://github.com/rscluster/reviewers/blob/main/docs/es/05-formatos.md),
  [desarrollo](https://github.com/rscluster/reviewers/blob/main/docs/es/06-desarrollo.md)

API documentation is published on [docs.rs](https://docs.rs/reviewers).

## Minimum supported Rust version

Rust 1.97.0 (edition 2024).

## Contributing

See [CONTRIBUTING.md](https://github.com/rscluster/reviewers/blob/main/CONTRIBUTING.md)
and [CODE_OF_CONDUCT.md](https://github.com/rscluster/reviewers/blob/main/CODE_OF_CONDUCT.md).
For security issues, follow [SECURITY.md](https://github.com/rscluster/reviewers/blob/main/SECURITY.md).

## Changelog

See [CHANGELOG.md](https://github.com/rscluster/reviewers/blob/main/CHANGELOG.md).

## License

GPL-3.0-only. Copyright (C) 2026 xscriptor <x@xscriptor.com>. See
[LICENSE](https://github.com/rscluster/reviewers/blob/main/LICENSE).
