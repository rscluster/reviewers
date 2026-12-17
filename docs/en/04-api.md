# API reference

The crate root exports the `formats` module and re-exports the most common
items:

```rust
pub mod formats;
pub use formats::{DocFormat, detect_format, parse_format, validate};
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
| `formats::links::Link` | struct | Extracted link with `line` and `target` |
| `formats::links::extract` | `fn(DocFormat, &str) -> Vec<Link>` | Extracts links from supported formats |
| `formats::links::anchors` | `fn(DocFormat, &str) -> HashSet<String>` | Collects same-file anchors |
| `formats::links::is_external` | `fn(&str) -> bool` | Detects external URL schemes |
| `formats::links::split_anchor` | `fn(&str) -> (String, Option<String>)` | Splits path and anchor |
| `formats::md::validate` | `fn(&str) -> Vec<String>` | Markdown validation |
| `formats::md::slugify` | `fn(&str) -> String` | Heading slug builder |
| `formats::md::heading_slugs` | `fn(&str) -> HashSet<String>` | Unique heading anchors |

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
    pub fn validate(text: &str) -> Vec<String>;
    pub fn slugify(title: &str) -> String;
    pub fn heading_slugs(text: &str) -> std::collections::HashSet<String>;
}
```

`formats::md::validate` is the same function called by `validate(DocFormat::Markdown, text)`.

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

### heading_slugs

`heading_slugs(text)` scans lines to collect unique Markdown heading anchors:

- Lines inside triple-backtick fences are skipped. Only backtick fences are
  recognized; tilde fences are not tracked by this helper.
- Only ATX headings with one to six `#` characters are recognized; indented
  headings are accepted because leading whitespace is trimmed.
- Empty heading titles are skipped.
- The base anchor comes from `slugify(title)`. Repeated anchors receive suffixes
  `-1`, `-2`, and so on in source order.
- Returns an unordered `HashSet<String>`. Unlike the validator, duplicate
  headings are not reported as errors; they are disambiguated with suffixes.

## Validation scope and guarantees

- `validate` never panics on arbitrary `&str` input by design; treat any panic
  as a bug and report it with a minimal reproducer.
- Validators are deterministic for the same input except for error ordering
  from hash-map iteration in the few checks noted above.
- Passing a document to `validate` does not certify that it conforms to the
  complete language specification. Consult the [format reference](05-formats.md)
  for each validator's coverage and limits.
