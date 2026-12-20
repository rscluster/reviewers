# API reference

The crate root exports the `changelog`, `counts`, `editorconfig`, `formats`,
`hygiene`, `imports` and `semver` modules and re-exports the most common items:

```rust
pub mod changelog;
pub mod counts;
pub mod editorconfig;
pub mod formats;
pub mod hygiene;
pub mod imports;
pub mod semver;
pub use counts::{CommentSyntax, Counts, count};
pub use formats::{
    Diagnostic, DocFormat, InstanceError, detect_format, parse_format, validate,
    validate_diagnostics, validate_instance,
};
pub use imports::{Import, ImportKind};
pub use semver::Version;
```

## Public items

| Item | Signature | Description |
| --- | --- | --- |
| `DocFormat` | enum | Supported document formats |
| `DocFormat::ALL` | `&'static [DocFormat]` | Every format in detection order |
| `DocFormat::as_str` | `fn(self) -> &'static str` | Canonical format name |
| `DocFormat::extensions` | `fn(self) -> &'static [&'static str]` | Recognized extensions |
| `DocFormat::matches_path` | `fn(self, path: &Path) -> bool` | Path detection for one format |
| `parse_format` | `fn(&str) -> Option<DocFormat>` | Name and alias parsing |
| `detect_format` | `fn(&Path) -> Option<DocFormat>` | Path-based detection |
| `validate` | `fn(DocFormat, &str) -> Vec<String>` | Validates document text |
| `Diagnostic` | struct | `line: Option<usize>` and `message: String` |
| `validate_diagnostics` | `fn(DocFormat, &str) -> Vec<Diagnostic>` | Validates with parsed line metadata |
| `validate_instance` | `fn(&str, &str) -> Result<Vec<String>, InstanceError>` | Validates a JSON instance against a JSON Schema |
| `InstanceError` | enum | Schema or instance parse failure |
| `formats::links::Link` | struct | Extracted link with `line` and `target` |
| `formats::links::extract` | `fn(DocFormat, &str) -> Vec<Link>` | Extracts links from supported formats |
| `formats::links::anchors` | `fn(DocFormat, &str) -> HashSet<String>` | Collects same-file anchors |
| `formats::links::supports_anchors` | `fn(DocFormat) -> bool` | Whether a format defines anchors |
| `formats::links::is_external` | `fn(&str) -> bool` | Detects external URL schemes |
| `formats::links::split_anchor` | `fn(&str) -> (String, Option<String>)` | Splits path and anchor |
| `imports::Import` | struct | Extracted import with `line`, `specifier`, `kind` |
| `imports::ImportKind` | enum | `Static`, `Export`, `Require`, `Dynamic` |
| `imports::SOURCE_EXTENSIONS` | `&'static [&'static str]` | Extensions tried by `resolve` |
| `imports::is_supported` | `fn(&Path) -> bool` | Whether a path is a JS/TS source file |
| `imports::extract` | `fn(&str) -> Vec<Import>` | Extracts imports from source text |
| `imports::is_relative` | `fn(&str) -> bool` | Whether a specifier is relative |
| `imports::is_external` | `fn(&str) -> bool` | Whether a specifier is neither relative nor absolute |
| `imports::resolve` | `fn(&Path, &str, impl Fn(&Path) -> bool) -> Option<PathBuf>` | Resolves a relative/absolute specifier through a caller closure |
| `formats::md::Heading` | struct | Heading `level`, `title` and `slug` |
| `formats::md::validate` | `fn(&str) -> Vec<String>` | Markdown validation |
| `formats::md::slugify` | `fn(&str) -> String` | Heading slug builder |
| `formats::md::headings` | `fn(&str) -> Vec<Heading>` | Ordered Markdown heading outline |
| `formats::md::heading_slugs` | `fn(&str) -> HashSet<String>` | Unique heading anchors |
| `formats::md::toc` | `fn(&str) -> String` | Renders a Markdown table of contents |
| `formats::md::render_toc` | `fn(&[Heading]) -> String` | Renders a TOC from heading entries |
| `changelog::validate` | `fn(&str) -> Report` | Keep a Changelog validation |
| `changelog::notes` | `fn(&str, &str) -> Option<String>` | Extracts a version section body |
| `changelog::Version` | struct | Parsed `version` and optional `date` |
| `changelog::Report` | struct | `versions` and `errors` |
| `editorconfig::validate` | `fn(&str) -> Report` | EditorConfig validation |
| `editorconfig::matches` | `fn(&str, &str) -> bool` | Matches a section glob against a path |
| `editorconfig::glob_matches` | `fn(&str, &str) -> bool` | Matches a raw EditorConfig glob |
| `editorconfig::Report` | struct | `sections` and `errors` |
| `semver::parse` | `fn(&str) -> Option<Version>` | Parses SemVer 2.0.0 (optional leading `v`) |
| `semver::is_valid` | `fn(&str) -> bool` | Validates a semantic version |
| `semver::Version` | struct | Parsed version with `major`, `minor`, `patch`, `pre`, `build` |
| `count` | `fn(&str, CommentSyntax) -> Counts` | Classifies code, comment and blank lines |
| `Counts` | struct | `code`, `comments` and `blank` line counts |
| `CommentSyntax` | struct | Line comment tokens, optional block pair and nesting |
| `CommentSyntax` presets | associated constants | `NONE`, `C_STYLE`, `C_NESTED`, `SLASH`, `HASH`, `DASH`, `HTML`, `PHP`, `LUA`, `HASKELL`, `CMAKE` |
| `hygiene::DEFAULT_MAX_LINE_LENGTH` | `usize` | Default line-length limit (`120`) |
| `hygiene::check` | `fn(&str, Options) -> Report` | Checks BOM, CRLF, trailing whitespace, final newline and long lines |
| `hygiene::check_file` | `fn(&str, &str, Options) -> FileReport` | Checks one named document without IO |
| `hygiene::check_files` | `fn(I, Options) -> Summary` | Checks a batch of `(path, text)` pairs without IO |
| `hygiene::Options` | struct | `max_line_length: Option<usize>` and `allow_crlf: bool` |
| `hygiene::Report` | struct | `issues: Vec<Issue>` and `is_valid()` |
| `hygiene::FileReport` | struct | `path: String`, `issues: Vec<Issue>` and `is_valid()` |
| `hygiene::Summary` | struct | `files: usize`, `results: Vec<FileReport>` and aggregate helpers |
| `hygiene::Issue` | struct | `line: usize`, `kind: IssueKind`, `message: String` |
| `hygiene::IssueKind` | enum | `Bom`, `Crlf`, `TrailingWhitespace`, `MissingFinalNewline`, `LongLine`; `as_str()` |
| `formats::env::Entry` | struct | Dotenv assignment with `line` and `key` |
| `formats::env::entries` | `fn(&str) -> Vec<Entry>` | Lists valid dotenv assignments in source order |
| `formats::env::keys` | `fn(&str) -> Vec<String>` | Unique dotenv keys in first-seen order |

## DocFormat

`DocFormat` derives `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`.

| Variant | `as_str()` |
| --- | --- |
| `OpenApi` | `openapi` |
| `AsyncApi` | `asyncapi` |
| `JsonSchema` | `jsonschema` |
| `Json` | `json` |
| `Jsonc` | `jsonc` |
| `Json5` | `json5` |
| `Jsonl` | `jsonl` |
| `Toml` | `toml` |
| `Yaml` | `yaml` |
| `Markdown` | `md` |
| `Svg` | `svg` |
| `Xml` | `xml` |
| `Ini` | `ini` |
| `Properties` | `properties` |
| `Env` | `env` |
| `Csv` | `csv` |
| `Tsv` | `tsv` |
| `Hcl` | `hcl` |
| `Kdl` | `kdl` |
| `Graphql` | `graphql` |
| `Sql` | `sql` |
| `Proto` | `proto` |
| `Html` | `html` |
| `Rst` | `rst` |
| `Asciidoc` | `adoc` |
| `Org` | `org` |
| `Tex` | `tex` |
| `Typst` | `typ` |
| `Text` | `text` |
| `Po` | `po` |
| `Bib` | `bib` |
| `Diff` | `diff` |
| `Srt` | `srt` |
| `Vtt` | `vtt` |
| `Ics` | `ics` |
| `Css` | `css` |
| `Dockerfile` | `dockerfile` |
| `Ron` | `ron` |

### DocFormat::ALL

`DocFormat::ALL` lists every variant in this order:

```text
OpenApi, AsyncApi, JsonSchema, Json, Jsonc, Json5, Jsonl, Toml, Yaml,
Markdown, Svg, Xml, Ini, Properties, Env, Csv, Tsv, Hcl, Kdl, Graphql,
Sql, Proto, Html, Rst, Asciidoc, Org, Tex, Typst, Text, Po, Bib, Diff,
Srt, Vtt, Ics, Css, Dockerfile, Ron
```

The order matters for `detect_format`: the first format whose `matches_path`
returns `true` wins. This is why OpenAPI, AsyncAPI and JSON Schema appear
before JSON and YAML.

### DocFormat::extensions

Returns the file extensions recognized by the format. Matching is performed on
the lowercased extension without the leading dot. See the detection metadata
table in the [format reference](05-formats.md) for the full list.

### DocFormat::matches_path

`matches_path(path)` returns `true` when either of these conditions holds:

1. The lowercased file name matches a special filename for that format.
2. The lowercased last extension is contained in `extensions()`.

Special filename examples:

| Format | Special filenames |
| --- | --- |
| `OpenApi` | `openapi.json`, `openapi.yaml`, `openapi.yml`, `swagger.json`, `swagger.yaml`, `swagger.yml` |
| `AsyncApi` | `asyncapi.json`, `asyncapi.yaml`, `asyncapi.yml` |
| `JsonSchema` | any name ending in `.schema.json`, `.schema.yaml` or `.schema.yml` |
| `Toml` | `Cargo.lock` |
| `Ini` | `.editorconfig`, `.gitconfig`, `.npmrc` |
| `Env` | `.env` or any name starting with `.env.` |
| `Dockerfile` | `Dockerfile`, `Containerfile`, or names ending in `.dockerfile` or `.containerfile` |

Non-UTF-8 paths or extensions do not match.

## parse_format

Maps a format name to `DocFormat`. The input is lowercased with ASCII rules and
matched exactly; leading or trailing spaces are not removed. Returns `None` for
unknown names.

| Format | Accepted names and aliases |
| --- | --- |
| `OpenApi` | `openapi`, `swagger` |
| `AsyncApi` | `asyncapi` |
| `JsonSchema` | `jsonschema`, `json-schema`, `schema` |
| `Json` | `json` |
| `Jsonc` | `jsonc` |
| `Json5` | `json5` |
| `Jsonl` | `jsonl`, `ndjson` |
| `Toml` | `toml` |
| `Yaml` | `yaml`, `yml` |
| `Markdown` | `markdown`, `md`, `mdown`, `mkd`, `mdx` |
| `Svg` | `svg` |
| `Xml` | `xml` |
| `Ini` | `ini`, `editorconfig` |
| `Properties` | `properties` |
| `Env` | `env`, `dotenv` |
| `Csv` | `csv` |
| `Tsv` | `tsv`, `tab` |
| `Hcl` | `hcl`, `terraform`, `tf` |
| `Kdl` | `kdl` |
| `Graphql` | `graphql`, `gql` |
| `Sql` | `sql` |
| `Proto` | `proto`, `protobuf` |
| `Html` | `html`, `htm` |
| `Rst` | `rst`, `restructuredtext` |
| `Asciidoc` | `adoc`, `asciidoc` |
| `Org` | `org` |
| `Tex` | `tex`, `latex` |
| `Typst` | `typ`, `typst` |
| `Text` | `text`, `txt`, `plain` |
| `Po` | `po`, `pot`, `gettext` |
| `Bib` | `bib`, `bibtex` |
| `Diff` | `diff`, `patch` |
| `Srt` | `srt` |
| `Vtt` | `vtt`, `webvtt` |
| `Ics` | `ics`, `ical`, `icalendar` |
| `Css` | `css`, `scss`, `less` |
| `Dockerfile` | `dockerfile`, `containerfile` |
| `Ron` | `ron` |

Some extensions recognized by `detect_format` are intentionally not
`parse_format` aliases, for example `geojson`, `ipynb`, `rest`, `ddl`, `dml`,
`sty`, `cls` and `log`.

## detect_format

```rust
pub fn detect_format(path: &Path) -> Option<DocFormat>
```

Tries each format in `DocFormat::ALL` order and returns the first one whose
`matches_path` returns `true`. Filename and extension comparisons are ASCII
case-insensitive. Returns `None` when nothing matches or when the filename or
extension is not valid UTF-8.

Because special filenames are checked before extensions and `DocFormat::ALL`
puts the structured specification formats first, these paths resolve as shown:

| Path | Detected format |
| --- | --- |
| `openapi.yaml` | `OpenApi` |
| `swagger.yml` | `OpenApi` |
| `asyncapi.json` | `AsyncApi` |
| `user.schema.json` | `JsonSchema` |
| `config.yml` | `Yaml` |
| `Cargo.lock` | `Toml` |
| `.editorconfig` | `Ini` |
| `.env.production` | `Env` |
| `.envrc` | `None` |
| `app.dockerfile` | `Dockerfile` |
| `Dockerfile.dev` | `None` |
| `data.ndjson` | `Jsonl` |
| `README.mdx` | `Markdown` |
| `image.svg` | `Svg` |
| `styles.scss` | `Css` |

## validate

```rust
pub fn validate(format: DocFormat, text: &str) -> Vec<String>
```

Strips a single leading U+FEFF BOM from `text`, dispatches to the format
validator and returns the errors. An empty vector means valid. The function
performs no IO and never mutates external state.

### Error conventions

| Formats | Style |
| --- | --- |
| JSON, JSONC, JSON5, TOML, YAML, HCL, KDL, GraphQL, SQL, CSS, XML, BibTeX, RON | Single first error prefixed with the format name, e.g. `JSON: line 2: ...` |
| Protocol Buffers | Single first error prefixed `protobuf: ` (lowercase) |
| JSONL | One error per bad line: `line N: JSON: ...` |
| SVG | XML scan failure as `SVG: line N: ...`; structural errors as `line N: ...` |
| OpenAPI, AsyncAPI | Parse failure as one prefixed error; structural checks as multiple `OpenAPI: ...` or `AsyncAPI: ...` errors with logical paths |
| JSON Schema | Parse failure as `JSON Schema: ...`; structural errors as `JSON Schema: path: ...` |
| Markdown, RST, AsciiDoc, Org, TeX, Typst, Text, INI, Properties, Env, CSV, TSV, HTML, Dockerfile, Diff, SRT, VTT, ICS | Multiple errors, mostly `line N: ...`; some add standalone messages such as `missing level-1 heading (use '# Title')`, `missing WEBVTT header` or `Dockerfile has no FROM instruction` |

The exact messages are human-readable English text. Error ordering is usually
source order, but checks that iterate hash maps (for example unused Markdown
definitions or some parameter maps) may emit errors in an arbitrary order.

## Diagnostics

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: Option<usize>,
    pub message: String,
}

pub fn validate_diagnostics(format: DocFormat, text: &str) -> Vec<Diagnostic>;
```

`validate_diagnostics` runs the same validation as `validate` and returns one
`Diagnostic` per message. `message` is the original human-readable error text;
`line` is the first positive 1-based line number found in the message (`line
N:` patterns, including prefixed parsers such as `JSON: line N: ...`), or
`None` when the message has no line information. `validate` remains unchanged
and returns `Vec<String>`. The function is pure and performs no IO.

## formats::links

The links module is public and exposes pure extraction and classification:

```rust
pub mod links {
    pub struct Link {
        pub line: usize,
        pub target: String,
    }

    pub fn extract(format: DocFormat, text: &str) -> Vec<Link>;
    pub fn anchors(format: DocFormat, text: &str) -> std::collections::HashSet<String>;
    pub fn supports_anchors(format: DocFormat) -> bool;
    pub fn is_external(target: &str) -> bool;
    pub fn split_anchor(target: &str) -> (String, Option<String>);
}
```

`Link` derives `Debug`, `Clone`, `PartialEq` and `Eq`.

### extract

`extract(format, text)` strips a leading BOM and returns links in source order:

- Markdown: inline links (`[label](target)`, including `<...>` targets and
  optional titles) and reference definitions (`[label]: target`). Front matter,
  fenced code blocks and inline code spans are ignored.
- HTML: `href` and `src` attributes, skipping comments, declarations and raw
  `script`/`style` contents.
- CSS: `url(...)` and `@import` (quoted or unquoted), skipping comments,
  string contents and fragment-only `url(#...)` references.
- SVG and XML: `href`, `src` and any namespaced `*:href` attribute.
- reStructuredText: embedded hyperlinks, image/figure/include/literalinclude
  directives, standalone targets, same-file references (`target_`,
  `` `target`_ ``, `:ref:`) and Sphinx `:doc:`/`:download:` roles.
- AsciiDoc: `link:`, `xref:`, `<<target>>`, `image::`, `image:` and
  `include::` macros.
- Org: `[[target]]` file, URL, custom-ID and headline links.
- TeX: `\href`, `\url`, `\nolinkurl`, `\includegraphics`, `\input`,
  `\include`, `\lstinputlisting`, `\verbatiminput`, `\hyperref`,
  `\hyperlink` and label references (`\ref`, `\eqref`, `\pageref`,
  `\autoref`, `\vref`, `\cref`, `\Cref`, `\nameref`).
- Typst: `#link`, `#image`, `#include`, `#import` (package imports starting
  with `@` skipped), `#read`, `#bibliography`, `#ref(<label>)` and `@label`.
- BibTeX: `url` and `file` fields plus `\url{...}` inside field values.
- Protocol Buffers: `import`, `import public` and `import weak` paths.
- OpenAPI, AsyncAPI, JSON Schema, JSON, JSONC, JSON5, JSON Lines and YAML:
  non-fragment `$ref` targets; same-file `#...` references are skipped.
- iCalendar: `URL`, `SOURCE`, `ATTACH`, `IMAGE` and `CONFERENCE` properties.
- Other formats return an empty vector.

No IO or network access is performed; callers decide how to resolve paths.

### anchors

`anchors(format, text)` returns same-file anchors:

- Markdown: heading slugs from `heading_slugs`.
- HTML: `id` attributes and `name` attributes on `<a>`.
- SVG and XML: `id` attributes.
- reStructuredText: explicit `.. _label:` targets and heading slugs.
- AsciiDoc: `[[id]]`, `[#id]`, `anchor:id[]` and heading IDs.
- Org: `#+NAME:`, `:CUSTOM_ID:`, `:ID:`, `<<target>>` and headings.
- TeX: `\label` and `\hypertarget`.
- Typst: `<label>` definitions.
- Other formats return an empty set.

### supports_anchors

`supports_anchors(format)` returns `true` for Markdown, HTML, SVG, XML,
reStructuredText, AsciiDoc, Org, TeX and Typst, and `false` for formats whose
`anchors` result is always empty. Callers that validate cross-file anchors use
it to tell an unsupported format apart from a target document with no anchors.

### is_external and split_anchor

`is_external(target)` compares ASCII case-insensitively against `http://`,
`https://`, `mailto:`, `tel:`, `ftp:`, `//`, `data:`, `javascript:` and
`blob:`.

`split_anchor(target)` splits at the first `#` and removes any `?query` from
the resulting path and anchor, returning `(path, Option<anchor>)`. A target
with no `#` returns `(path_without_query, None)`.

## formats::md

The Markdown module is public:

```rust
pub mod md {
    pub struct Heading {
        pub level: usize,
        pub title: String,
        pub slug: String,
    }

    pub fn validate(text: &str) -> Vec<String>;
    pub fn slugify(title: &str) -> String;
    pub fn headings(text: &str) -> Vec<Heading>;
    pub fn heading_slugs(text: &str) -> std::collections::HashSet<String>;
}
```

`Heading` derives `Debug`, `Clone`, `PartialEq` and `Eq`.
`formats::md::validate` is the same function called by
`validate(DocFormat::Markdown, text)`.

### slugify

`slugify(title)` builds a GitHub-style anchor base:

- ASCII letters are lowercased and ASCII digits are kept.
- Whitespace, `-` and `_` become a single `-`, but only after at least one
  alphanumeric character and never twice in a row.
- All other characters, including punctuation and non-ASCII letters, are
  dropped.
- Leading and trailing hyphens are removed.

Examples: `Hello, World!` becomes `hello-world`; `snake_case` becomes
`snake-case`; a title made only of punctuation becomes an empty string.

### headings

`headings(text)` scans lines and returns an ordered `Vec<Heading>`:

- Lines inside backtick or tilde fenced code blocks (three or more fence
  characters) and YAML front matter delimited by `---` or `...` are skipped.
- Only ATX headings with one to six `#` characters are recognized; indented
  headings are accepted because leading whitespace is trimmed.
- Empty heading titles are skipped.
- Each heading carries its `level`, trimmed `title` and unique `slug`. The base
  anchor comes from `slugify(title)`. Repeated anchors receive suffixes `-1`,
  `-2`, and so on in source order.
- Unlike the validator, duplicate headings are not reported as errors; they are
  disambiguated with suffixes.

### heading_slugs

`heading_slugs(text)` returns the slugs produced by `headings(text)` as an
unordered `HashSet<String>`, so iteration order is not defined.

## JSON Schema instance validation

```rust
pub fn validate_instance(schema: &str, instance: &str) -> Result<Vec<String>, InstanceError>;
```

`schema` may be JSON or YAML (parsed with the shared structured loader);
`instance` must be strict JSON. Both inputs have one leading BOM stripped. The
function returns `Ok(errors)` with an empty vector when the instance matches,
or `Err(InstanceError::Schema(message))` / `Err(InstanceError::Instance(message))`
when either text fails to parse. `InstanceError` implements `Display` and
`std::error::Error`.

Validated keywords:

- `type` (single name or array; `object`, `array`, `string`, `number`,
  `integer`, `boolean`, `null`; unknown names match anything);
- `required`, `properties` and `additionalProperties: false` for objects;
- `items` (single schema) for arrays;
- `enum` and `const` for any value;
- `minLength` and `maxLength` measured in characters for strings;
- `minimum` and `maximum` for numbers;
- boolean schemas: `true` accepts any value and `false` rejects every value.

Errors use `$`, `$.key` and `$[index]` paths. `$ref` targets,
`pattern`/`format`, composition keywords and JSON Schema dialect selection are
not evaluated by this function.

## changelog

```rust
pub mod changelog {
    pub struct Version {
        pub version: String,
        pub date: Option<String>,
    }

    pub struct Report {
        pub versions: Vec<Version>,
        pub errors: Vec<String>,
    }

    pub fn validate(text: &str) -> Report;
}
```

`Version` and `Report` derive `Debug`, `Clone`, `PartialEq` and `Eq`.
`Report::is_valid()` returns `true` when `errors` is empty.

`changelog::validate(text)` validates a Keep a Changelog document without any
IO:

- Requires a top-level `# ` title;
- Parses `## ` version headings as `[version]` or the first token; bracketed
  versions may be followed by a date in parentheses;
- `Unreleased` (case-insensitive) does not need a date; other versions need a
  `YYYY-MM-DD` date with month 1–12, day 1–31 and year >= 1970;
- Accepts `### ` change sections `Added`, `Changed`, `Deprecated`, `Removed`,
  `Fixed` and `Security` (case-insensitive, optional text after ` - `);
- Ignores fenced code blocks.

## editorconfig

```rust
pub mod editorconfig {
    pub struct Report {
        pub sections: usize,
        pub errors: Vec<String>,
    }

    pub fn validate(text: &str) -> Report;
}
```

`Report` derives `Debug`, `Clone`, `PartialEq` and `Eq`.
`Report::is_valid()` returns `true` when `errors` is empty.

`editorconfig::validate(text)` strips a leading BOM and validates an
`.editorconfig` document without IO:

- `root = true` is required before the first section; other top-level keys are
  rejected;
- section headers are `[name]` with a non-empty name;
- properties must use `key = value` inside a section;
- known values are checked for `indent_style`, `end_of_line`, `charset`,
  `trim_trailing_whitespace`, `insert_final_newline`, `indent_size`,
  `max_line_length` and `tab_width`.

Comments start with `#` or `;`. Errors include `line N:` prefixes where
applicable. The function returns the section count and error list in a `Report`.

## counts

```rust
pub mod counts {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Counts {
        pub code: usize,
        pub comments: usize,
        pub blank: usize,
    }

    impl Counts {
        pub fn total(&self) -> usize;
    }

    #[derive(Debug, Clone, Copy)]
    pub struct CommentSyntax<'a> {
        pub line: &'a [&'a str],
        pub block: Option<(&'a str, &'a str)>,
        pub nested: bool,
    }

    impl<'a> CommentSyntax<'a> {
        pub const NONE: Self;
        pub const fn new(
            line: &'a [&'a str],
            block: Option<(&'a str, &'a str)>,
        ) -> Self;
        pub const fn lines(line: &'a [&'a str]) -> Self;
        pub const fn block(open: &'a str, close: &'a str) -> Self;
        pub const fn nested(self) -> Self;
    }

    pub fn count(text: &str, syntax: CommentSyntax) -> Counts;
}
```

`counts::count` classifies each line of `text` as code, comment or blank
without IO. The caller supplies comment tokens through `CommentSyntax`: line
comments (`//`, `#`, `--`, ...), an optional block pair (`/* */`, `<!-- -->`,
...), and whether block comments nest. Single, double and backtick string
literals are skipped so comment markers inside them are ignored.

A line is `comments` when it contains only whitespace and comment text,
including blank lines inside a block comment. A line with code before or after
a comment marker is `code`. A line with only whitespace outside comments is
`blank`. `Counts::total()` returns `code + comments + blank`.

```rust
use reviewers::{CommentSyntax, count};

let counts = count(
    "/* head */\nlet x = \"// not a comment\"; // trailing\n\n",
    CommentSyntax::new(&["//"], Some(("/*", "*/"))),
);
assert_eq!(counts.code, 1);
assert_eq!(counts.comments, 1);
assert_eq!(counts.blank, 1);
assert_eq!(counts.total(), 3);
```

## imports

```rust
pub mod imports {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ImportKind {
        Static,
        Export,
        Require,
        Dynamic,
    }

    impl ImportKind {
        pub fn as_str(self) -> &'static str;
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Import {
        pub line: usize,
        pub specifier: String,
        pub kind: ImportKind,
    }

    pub const SOURCE_EXTENSIONS: &[&str];

    pub fn is_supported(path: &Path) -> bool;
    pub fn extract(source: &str) -> Vec<Import>;
    pub fn is_relative(specifier: &str) -> bool;
    pub fn is_external(specifier: &str) -> bool;
    pub fn resolve(
        from_file: &Path,
        specifier: &str,
        exists: impl Fn(&Path) -> bool,
    ) -> Option<PathBuf>;
}
```

`extract(source)` returns imports in source order with a 1-based `line`.
It recognizes static `import` declarations, `export ... from` re-exports,
`require()` calls and dynamic `import()`, ignoring comments, string/regex
contents, member accesses (`obj.import`, `obj.require`) and template literals
containing `${...}`. `ImportKind::as_str` returns `import`, `export`, `require`
or `dynamic`.

`is_supported(path)` recognizes `.js`, `.jsx`, `.mjs`, `.cjs`, `.ts`, `.tsx`,
`.mts` and `.cts` (case-insensitive). `is_relative` matches `.`, `..`, `./...`
and `../...`; `is_external` is true for every specifier that is neither
relative nor absolute. Absolute specifiers include `/...`, `\...` and Windows
drive-prefixed paths (`C:/...`, `C:\...`) consistently on every platform.

`resolve` returns `None` for external specifiers. For relative or absolute
specifiers it strips any `?query` or `#fragment`, resolves against the parent
of `from_file`, and tests candidates with `exists`: the exact path, appended
`SOURCE_EXTENSIONS` (`.ts`, `.tsx`, `.mts`, `.cts`, `.d.ts`, `.js`, `.jsx`,
`.mjs`, `.cjs`, `.json`) when the target has no extension and does not end in a
directory separator (`/` on every platform, plus `\` on Windows), TypeScript
replacements for `.js`/`.jsx`/`.mjs`/`.cjs`, and `index.*` fallbacks. No
filesystem access is performed.

## hygiene

```rust
pub mod hygiene {
    pub const DEFAULT_MAX_LINE_LENGTH: usize = 120;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum IssueKind {
        Bom,
        Crlf,
        TrailingWhitespace,
        MissingFinalNewline,
        LongLine,
    }

    impl IssueKind {
        pub fn as_str(self) -> &'static str;
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Issue {
        pub line: usize,
        pub kind: IssueKind,
        pub message: String,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct Options {
        pub max_line_length: Option<usize>,
        pub allow_crlf: bool,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Report {
        pub issues: Vec<Issue>,
    }

    impl Report {
        pub fn is_valid(&self) -> bool;
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct FileReport {
        pub path: String,
        pub issues: Vec<Issue>,
    }

    impl FileReport {
        pub fn is_valid(&self) -> bool;
    }

    #[derive(Debug, Clone, PartialEq, Eq, Default)]
    pub struct Summary {
        pub files: usize,
        pub results: Vec<FileReport>,
    }

    impl Summary {
        pub fn is_valid(&self) -> bool;
        pub fn invalid_files(&self) -> usize;
        pub fn issue_count(&self) -> usize;
        pub fn invalid(&self) -> impl Iterator<Item = &FileReport>;
    }

    pub fn check(text: &str, options: Options) -> Report;
    pub fn check_file(path: &str, text: &str, options: Options) -> FileReport;
    pub fn check_files<I, P, T>(files: I, options: Options) -> Summary
    where
        I: IntoIterator<Item = (P, T)>,
        P: AsRef<str>,
        T: AsRef<str>;
}
```

`check` strips a leading UTF-8 BOM (reported on line 1) and splits lines on
LF. A trailing CR is reported as `crlf` per line unless `allow_crlf` is true;
trailing spaces or tabs are reported per line; lines longer than
`max_line_length` characters are reported as `long-line`; a non-empty text
without a final LF is reported once as `missing-final-newline` on its last
line. The `message` strings are English and include the `line N:` prefix.
`IssueKind::as_str` returns `bom`, `crlf`, `trailing-whitespace`,
`missing-final-newline` or `long-line`. `DEFAULT_MAX_LINE_LENGTH` is `120`.

`check_file` stores the caller-provided `path` verbatim in a `FileReport`.
`check_files` lazily consumes `(path, text)` pairs in input order, stores the
same path string and aggregates every report in `Summary.results` (including
valid files); `Summary::invalid()` filters documents with issues, while
`files`, `invalid_files()` and `issue_count()` provide counts. The path is
never opened or resolved and these helpers perform no IO.

## formats::env

```rust
pub mod env {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct Entry {
        pub line: usize,
        pub key: String,
    }

    pub fn entries(text: &str) -> Vec<Entry>;
    pub fn keys(text: &str) -> Vec<String>;
}
```

`entries` lists valid `KEY=VALUE` assignments in source order (1-based line),
handling a leading BOM and optional `export ` prefix and skipping comments,
blank lines, malformed lines, invalid variable names and lines inside
multi-line quoted values. `keys` returns the unique keys in order of first
appearance. Values are never returned by either helper.

## Validation scope and guarantees

- `validate` never panics on arbitrary `&str` input by design; treat any panic
  as a bug and report it with a minimal reproducer.
- Validators are deterministic for the same input except for error ordering
  from hash-map iteration in the few checks noted above.
- Passing a document to `validate` does not certify that it conforms to the
  complete language specification. Consult the [format reference](05-formats.md)
  for each validator's coverage and limits.
- `count` follows the same pure, panic-free conventions and performs no IO.
- `validate_instance`, `validate_diagnostics`, `changelog::validate`,
  `editorconfig::validate`, `counts::count`, the `hygiene` helpers, the
  `formats::env` helpers and the `imports` helpers follow the same pure,
  panic-free conventions and perform no IO.
