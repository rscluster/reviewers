# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Pure link extraction helpers under `formats::links`: `Link`, `extract`,
  `anchors`, `is_external` and `split_anchor` for Markdown, HTML, CSS, SVG,
  XML, reStructuredText, AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers,
  JSON/YAML `$ref` documents and iCalendar. No filesystem or network access is
  performed.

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
