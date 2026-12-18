# Format reference

This page documents every format supported by `reviewers`: how it is detected,
what its validator checks, what it does not check and how errors are reported.

All formats share these behaviors:

- `validate` strips one leading U+FEFF BOM before dispatching.
- Path detection compares the lowercased file name and the lowercased final
  extension using ASCII rules.
- Special filenames take precedence over ordinary extension matching.
- Error messages are English text. Some validators stop at the first parse
  error; others collect multiple structural errors. See the
  [API reference](04-api.md) for the global conventions.

## Detection metadata

| Format | `as_str()` | Extensions | `parse_format` aliases | Special filenames |
| --- | --- | --- | --- | --- |
| OpenAPI | `openapi` | `openapi` | `openapi`, `swagger` | `openapi.json`, `openapi.yaml`, `openapi.yml`, `swagger.json`, `swagger.yaml`, `swagger.yml` |
| AsyncAPI | `asyncapi` | `asyncapi` | `asyncapi` | `asyncapi.json`, `asyncapi.yaml`, `asyncapi.yml` |
| JSON Schema | `jsonschema` | `jsonschema`, `schema` | `jsonschema`, `json-schema`, `schema` | suffix `.schema.json`, `.schema.yaml`, `.schema.yml` |
| JSON | `json` | `json`, `geojson`, `webmanifest`, `ipynb`, `har`, `avsc` | `json` | none |
| JSONC | `jsonc` | `jsonc` | `jsonc` | none |
| JSON5 | `json5` | `json5` | `json5` | none |
| JSON Lines | `jsonl` | `jsonl`, `ndjson` | `jsonl`, `ndjson` | none |
| TOML | `toml` | `toml` | `toml` | `Cargo.lock` |
| YAML | `yaml` | `yaml`, `yml` | `yaml`, `yml` | none |
| Markdown | `md` | `md`, `markdown`, `mdown`, `mkd`, `mdx` | `markdown`, `md`, `mdown`, `mkd`, `mdx` | none |
| SVG | `svg` | `svg` | `svg` | none |
| XML | `xml` | `xml`, `xhtml`, `xsl`, `xslt`, `rss`, `atom`, `plist`, `csproj`, `vbproj`, `fsproj`, `props`, `targets`, `xaml`, `xsd`, `wsdl`, `resx`, `gpx`, `kml`, `xul`, `xht` | `xml` | none |
| INI | `ini` | `ini`, `cfg`, `conf`, `editorconfig`, `desktop` | `ini`, `editorconfig` | `.editorconfig`, `.gitconfig`, `.npmrc` |
| Java properties | `properties` | `properties` | `properties` | none |
| dotenv | `env` | `env` | `env`, `dotenv` | `.env`, any name starting with `.env.` |
| CSV | `csv` | `csv` | `csv` | none |
| TSV | `tsv` | `tsv`, `tab` | `tsv`, `tab` | none |
| HCL | `hcl` | `hcl`, `tf`, `tfvars`, `nomad` | `hcl`, `terraform`, `tf` | none |
| KDL | `kdl` | `kdl` | `kdl` | none |
| GraphQL | `graphql` | `graphql`, `gql` | `graphql`, `gql` | none |
| SQL | `sql` | `sql`, `ddl`, `dml` | `sql` | none |
| Protocol Buffers | `proto` | `proto` | `proto`, `protobuf` | none |
| HTML | `html` | `html`, `htm`, `shtml` | `html`, `htm` | none |
| reStructuredText | `rst` | `rst`, `rest` | `rst`, `restructuredtext` | none |
| AsciiDoc | `adoc` | `adoc`, `asciidoc` | `adoc`, `asciidoc` | none |
| Org | `org` | `org` | `org` | none |
| TeX | `tex` | `tex`, `latex`, `sty`, `cls` | `tex`, `latex` | none |
| Typst | `typ` | `typ` | `typ`, `typst` | none |
| Plain text | `text` | `txt`, `text`, `log` | `text`, `txt`, `plain` | none |
| gettext PO | `po` | `po`, `pot` | `po`, `pot`, `gettext` | none |
| BibTeX | `bib` | `bib`, `bibtex` | `bib`, `bibtex` | none |
| Unified diff | `diff` | `diff`, `patch` | `diff`, `patch` | none |
| SRT | `srt` | `srt` | `srt` | none |
| WebVTT | `vtt` | `vtt` | `vtt`, `webvtt` | none |
| iCalendar | `ics` | `ics`, `ical`, `ifb` | `ics`, `ical`, `icalendar` | none |
| CSS | `css` | `css`, `scss`, `less` | `css`, `scss`, `less` | none |
| Dockerfile | `dockerfile` | `dockerfile`, `containerfile` | `dockerfile`, `containerfile` | `Dockerfile`, `Containerfile`, suffix `.dockerfile`, `.containerfile` |
| RON | `ron` | `ron` | `ron` | none |

## API and schema contracts

### OpenAPI

**Error style:** parse failure returns one `OpenAPI: ...` error; structural
checks accumulate multiple `OpenAPI: ...` errors with paths such as
`#/paths/...`.

**Checks:**

- Accepts JSON or the built-in YAML subset. The root must be an object.
- Rejects unknown top-level fields except `x-` extensions. Allowed fields are
  `openapi`, `info`, `jsonSchemaDialect`, `servers`, `paths`, `webhooks`,
  `components`, `security`, `tags` and `externalDocs`.
- Requires `openapi` to be a `3.x` version string, `info.title` and
  `info.version` to be non-empty strings, and `paths` to be an object.
- Validates server arrays, path templates, path items, operations, parameters,
  request bodies, responses and media types.
- Checks path placeholders against declared path parameters and reports
  missing, mismatched or duplicate parameters. Path parameters must set
  `required: true`.
- Response codes must be `default`, three digits or `1XX` through `5XX`
  (uppercase `X` only).
- Validates component schemas, parameter schemas and media schemas with the
  shared JSON Schema node validator.
- Checks every local `$ref` pointer (`#/...`) for existence using JSON Pointer
  escaping. External references are ignored.
- Checks duplicate `operationId` values across path operations.

**Limits:**

- Does not distinguish OpenAPI 3.0 and 3.1 schema dialect semantics.
- Does not validate security schemes, callbacks, tag definitions, examples or
  `externalDocs` content.
- Does not resolve or dereference referenced schemas.
- Does not validate `operationId` uniqueness across webhook operations.

### AsyncAPI

**Error style:** parse failure returns one `AsyncAPI: ...` error; structural
checks accumulate multiple `AsyncAPI: ...` errors with paths such as
`#/channels/...`.

**Checks:**

- Accepts JSON or the built-in YAML subset. The root must be an object.
- Rejects unknown top-level fields except `x-` extensions. Allowed fields are
  `asyncapi`, `id`, `info`, `servers`, `defaultContentType`, `channels`,
  `operations`, `components`, `tags` and `externalDocs`.
- Requires an `asyncapi` `2.x` or `3.x` version string, `info` with non-empty
  `title` and `version`, and a `channels` object.
- Validates `servers` entries (`url`, `protocol`), `defaultContentType`
  (must be a media type string containing `/` when present), channel
  addresses, channel and operation parameters and local references.
- Checks channel template placeholders against declared parameters and reports
  missing or unused parameters.
- Validates messages, payloads, headers and component schemas using the shared
  JSON Schema node validator.
- For version 2, requires each channel to define `publish` or `subscribe` and
  each operation to include `message`.
- For version 3, validates top-level `operations` with `action` set to `send`
  or `receive` and unique `operationId` values.
- Checks every local `$ref` pointer and ignores external references.

**Limits:**

- Does not validate channel bindings, server variables, security, tags,
  examples or message traits.
- Version 3 channel objects do not require `publish` or `subscribe`.
- A v3 channel that still contains `publish` or `subscribe` is checked with the
  v2 operation rules.
- Does not resolve referenced schemas or messages.

### JSON Schema

**Error style:** parse failure returns one `JSON Schema: ...` error; structural
checks accumulate `JSON Schema: path: ...` errors, where `path` is logical such
as `#/properties/id/type`.

**Checks:**

- Accepts JSON or the built-in YAML subset through the shared structured
  loader. Root schemas may be objects or booleans.
- Validates schema keywords:
  - `type` must be a valid type string or a non-empty array of unique valid
    types: `null`, `boolean`, `object`, `array`, `number`, `string`, `integer`.
  - `enum` must be a non-empty array without duplicates.
  - `required` must be a non-empty array of unique non-empty strings.
  - `properties`, `patternProperties`, `$defs`, `definitions` and
    `dependentSchemas` must be objects whose values are valid schema nodes.
  - `items`, `additionalProperties`, `additionalItems`, `contains`,
    `propertyNames`, `not`, `if`, `then`, `else`, `unevaluatedProperties` and
    `unevaluatedItems` must be valid schema nodes; array-valued `items` is
    treated as a tuple and each element is validated.
  - `prefixItems`, `allOf`, `anyOf` and `oneOf` must be arrays of valid schema
    nodes; `allOf`, `anyOf` and `oneOf` must be non-empty.
  - `dependencies` must be an object; non-array values are validated as
    schemas.
  - Size and count keywords (`minLength`, `maxLength`, `minItems`, `maxItems`,
    `minProperties`, `maxProperties`, `minContains`, `maxContains`) must be
    non-negative integers.
  - Numeric bounds (`minimum`, `maximum`, `exclusiveMinimum`,
    `exclusiveMaximum`, `multipleOf`) must be finite numbers; `multipleOf`
    must be greater than zero.
  - `minLength`/`maxLength`, `minItems`/`maxItems` and
    `minProperties`/`maxProperties` ranges are checked for minimum greater
    than maximum.
  - Boolean keywords `uniqueItems`, `readOnly`, `writeOnly` and `deprecated`
    must be booleans.
  - String keywords such as `pattern`, `format`, `$schema`, `$id`, `title`,
    `description`, `$comment`, `contentEncoding` and `contentMediaType` must
    be strings.
- Checks every local `$ref` pointer and ignores external references.

**Limits:**

- Does not select or enforce a JSON Schema dialect from `$schema`.
- Does not compile regular expressions, assert `format` values or validate
  `default` and `examples` values.
- Does not check that `required` properties exist in `properties`.
- Does not validate array-valued `dependencies` or resolve referenced schemas.

**Instance validation:** `validate_instance(schema, instance)` validates a
strict JSON document against a JSON or YAML schema subset (`type`, `required`,
`properties`, `additionalProperties: false`, `items`, `enum`, `const`,
`minLength`, `maxLength`, `minimum`, `maximum` and boolean schemas). It reports
errors with `$` paths and does not evaluate `$ref`, `pattern`, `format`,
composition keywords or dialect selection.

## JSON family

### JSON

**Error style:** one prefixed first error, e.g. `JSON: line 2: ...` or
`JSON: unexpected end of input`.

**Checks:**

- Parses one strict JSON value plus optional trailing whitespace.
- Supports objects, arrays, strings with standard escapes and `\uXXXX`, numbers
  with fraction and exponent, and `true`, `false`, `null`.
- Rejects duplicate object keys, trailing commas, comments, single-quoted
  strings, unquoted keys, trailing characters after the root value, control
  characters in strings, invalid escapes and malformed numbers.

**Limits:**

- Reports only the first parser error.
- Whitespace uses Unicode whitespace rules rather than only ASCII JSON
  whitespace.
- Numbers are parsed as `f64`, so arbitrary precision is not preserved.
- Unicode surrogate pairs in `\u` escapes are not combined and are rejected.
- The parser is lightweight and is not a full RFC 8259 conformance suite.

### JSONC

**Error style:** one prefixed first error, either `JSONC: line N: ...` for an
unclosed block comment or `JSONC: ...` from the strict JSON parser.

**Checks:**

- Strips `//` line comments and `/* ... */` block comments while respecting
  double-quoted strings and escapes.
- Keeps newlines in place so parser error lines stay aligned.
- Rejects unclosed block comments.
- Parses the remaining text as strict JSON.

**Limits:**

- Does not allow trailing commas, single quotes or unquoted keys.
- Reports only the first error.

### JSON5

**Error style:** one prefixed first error `JSON5: ...`.

**Checks:**

- Accepts `//` and `/* ... */` comments, single-quoted strings, unquoted
  identifier keys, trailing commas, leading `+` numbers, hexadecimal numbers,
  `Infinity`, `NaN` and signed forms.
- Rejects duplicate object keys.

**Limits:**

- Implements a permissive subset of JSON5, not a full JSON5 validator.
- Hexadecimal numbers are accepted syntactically but stored as zero.
- Signed `-Infinity` and `-NaN` do not preserve the sign.
- Unknown escape sequences are accepted and invalid `\u` escapes are silently
  dropped.
- Reports only the first error.

### JSON Lines

**Error style:** accumulates one error per invalid non-empty line using
`line N: JSON: ...`.

**Checks:**

- Validates each non-empty line independently as strict JSON.
- Allows any JSON value per line, not only objects.
- Skips blank or whitespace-only lines and accepts a missing final newline.

**Limits:**

- Does not require records to be objects.
- Reports parser errors with their original parser text.
- Lines are validated in full; a line with trailing data is reported as an
  error.

## Config and data

### TOML

**Error style:** one prefixed first error `TOML: line N: ...`.

**Checks:**

- Parses tables `[a.b]`, array-of-tables headers `[[a]]`, dotted keys and
  key/value pairs with quoted or bare keys.
- Detects duplicate table headers and duplicate keys within the same table
  context.
- Supports basic and literal strings, multiline strings, escapes, arrays,
  inline tables, booleans, numbers and loose date/time tokens.
- Handles comments and line endings.

**Limits:**

- Reports only the first error.
- Does not validate real calendar dates or numeric ranges.
- Inline tables are restricted to one line.
- Does not detect all table/key redefinition conflicts, duplicate
  array-of-table entries or semantic type errors.
- Number and datetime recognition is lexical and permissive (for example,
  unusual underscore placement and leading zeros may be accepted).

### YAML

**Error style:** one prefixed first error `YAML: line N: ...`.

**Checks:**

- Splits multi-document streams on `---` and `...` boundaries and validates
  every document.
- Rejects tab characters in indentation.
- Parses block mappings, block sequences, nested blocks, flow arrays and flow
  maps, quoted scalars, block scalars, anchors and aliases within the built-in
  subset.
- Rejects duplicate mapping keys, except the merge key `<<`.
- Checks aliases against anchors defined earlier in the same document.
- Rejects unquoted `: ` inside plain scalar values, invalid flow collections,
  unclosed flow collections and text after quoted scalars.

**Limits:**

- Implements a practical YAML subset, not the full YAML 1.1 or 1.2
  specification.
- Tags are parsed syntactically but have no semantics.
- Merge keys (`<<`) are stored literally and do not merge keys.
- Aliases resolve to null for validation purposes and must refer to an earlier
  anchor.
- Block scalar contents are consumed without semantic validation.
- Multi-line plain and quoted scalar folding is not implemented.
- YAML 1.1 booleans such as `yes`, `no`, `on` and `off` remain strings.
- `parse_structured` uses only the first document when other validators load
  YAML.

### INI

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Skips blank lines and full-line `;` or `#` comments.
- Validates `[section]` headers: requires a closing `]` and a non-empty name.
- Requires `key = value` or `key: value` lines unless they are indented
  continuation lines inside a section.
- Rejects empty keys and detects duplicate keys within the same section,
  including repeated occurrences of the same section name.
- Reports unbalanced quotes in values.

**Limits:**

- Does not validate `.gitconfig` semantics; `.editorconfig` semantics are
  available through `editorconfig::validate`.
- Keys and sections are case-sensitive.
- Does not strip inline comments.
- Continuation lines are ignored rather than appended.
- Repeated section headers are accepted and share a key namespace.

### Java properties

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Joins continuation lines ending in an odd number of backslashes and reports
  a trailing continuation at end of file.
- Skips blank lines and `#` or `!` comment lines.
- Rejects empty property keys and duplicate keys (case-sensitive).
- Uses the first unescaped `=` or `:` as the separator.

**Limits:**

- Lines without `=` or `:` are silently ignored.
- Does not validate values, escape sequences, Unicode escapes or whitespace
  rules beyond trimming.
- Does not strip inline comments.

### dotenv

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Skips blank lines and `#` comments.
- Accepts an optional leading `export ` prefix.
- Requires `KEY=VALUE`.
- Validates variable names: first character `_` or ASCII letter, remaining
  characters `_` or ASCII alphanumeric.
- Detects duplicate variable names (case-sensitive).
- Tracks single-quoted and double-quoted values that span multiple lines and
  reports unclosed quotes.

**Limits:**

- Does not strip inline comments or decode escapes.
- Does not validate variable interpolation such as `${NAME}`.
- Only exact lowercase `export ` is recognized.
- Lines inside a multiline quoted value are not validated.

**Public helpers:** `formats::env::entries` lists valid assignments with line
numbers and `formats::env::keys` returns unique keys in first-seen order. Both
use the same comment, key and multiline quote rules as the validator and never
return values.

### CSV

**Error style:** multiple errors; width mismatches accumulate, while the first
fatal record syntax error stops further parsing.

**Checks:**

- Parses records with comma delimiters and supports quoted fields, doubled
  quotes (`""`), CRLF line endings and quoted fields spanning multiple lines.
- Uses the first record to establish the expected column count and reports
  width mismatches on later records, including the first record line.
- Skips blank lines when counting records.
- Rejects unclosed quoted fields, quotes in unquoted fields and unexpected
  characters after a closing quote.

**Limits:**

- No header semantics, duplicate column checks or comment support.
- Strict quoting rules: whitespace after a closing quote is an error.
- A lone carriage return is treated as ordinary data.
- Reports the first fatal syntax error but continues accumulating width
  mismatches found before it.

### TSV

**Error style:** same as CSV.

**Checks:**

- Uses the same state machine as CSV with a tab delimiter instead of a comma.
- Tabs inside quoted fields are preserved as content.

**Limits:** identical to CSV, with tab as the field separator.

### HCL

**Error style:** one prefixed first error `HCL: line N: ...`.

**Checks:**

- Lexical scan of `#` and `//` line comments and `/* ... */` block comments.
- Checks single-line quoted strings with escapes.
- Checks heredocs `<<MARKER` and `<<-MARKER` until their closing marker.
- Verifies balanced `{}`, `[]` and `()` delimiters with matching types.

**Limits:**

- Scanner only; does not parse attributes, blocks, expressions, interpolation
  or labels.
- Reports only the first error.
- Does not validate Terraform-specific semantics.
- Unclosed delimiter reporting names only the last unclosed delimiter.

### KDL

**Error style:** one prefixed first error `KDL: line N: ...`.

**Checks:**

- Lexical scan of `//`, `/-` line comments and nested `/* ... */` block
  comments.
- Checks quoted strings with escapes, raw strings `#"..."#` with matching
  hash counts and line-start type annotations.
- Verifies balanced `{}` and `()` delimiters.

**Limits:**

- Scanner only; does not validate KDL nodes, arguments, properties or values.
- Reports only the first error.
- Type annotation detection is heuristic and only recognizes annotations at the
  start of a line.
- Tracks `{}` and `()` only.

### RON

**Error style:** one prefixed first error `RON: line N: ...`.

**Checks:**

- Parses one top-level RON value with `//` comments, nested `/* ... */`
  comments, strings, character literals, tuples, named structs, lists, maps,
  atoms and `#` attributes.
- Requires commas between items where applicable and allows trailing commas.
- Rejects duplicate map keys when the key is a string or character literal.
- Rejects unclosed strings, characters, comments and trailing characters after
  the top-level value.

**Limits:**

- No schema, type or field-name validation.
- Duplicate named struct fields are not detected.
- Numeric syntax is permissive and does not validate atom values as numbers.
- Raw identifiers and the full RON grammar are not supported.
- Reports only the first error.

## Markup and web

### XML

**Error style:** one prefixed first error `XML: line N: ...`.

**Checks:**

- Validates tag structure: matching opening and closing tags, unclosed
  elements, unexpected closing tags, multiple root elements and a required
  root element.
- Validates attribute syntax: whitespace before attributes, quoted values,
  duplicate attributes per tag, unclosed values and `<` inside values.
- Validates comments (`--` forbidden inside), CDATA sections inside the root,
  processing instructions and `DOCTYPE` placement.
- Validates entity references: terminated `&...;`, numeric references with
  digits and named reference character rules.
- Allows whitespace outside the root element only.

**Limits:**

- Does not validate namespaces, DTDs, schemas, attribute semantics or IDs.
- Entity values are not expanded or decoded.
- Does not validate XML declaration version or encoding values.
- Reports only the first error; only the innermost unclosed element is named.

### SVG

**Error style:** XML scan failures are returned as `SVG: line N: ...`;
structural SVG checks return multiple `line N: ...` errors.

**Checks:**

- Reuses the XML tag scanner for well-formedness.
- Requires the root element name to be exactly `svg` (case-sensitive).
- Detects duplicate `id` attribute values across the document.
- Resolves `href` and `*:href` references starting with `#` and `url(#...)`
  references in attribute values against collected IDs.

**Limits:**

- Does not require namespaces, `xmlns`, `viewBox` or dimensions.
- Does not validate SVG element or attribute names, styles or paths.
- External references are ignored.
- Forward references are allowed because all IDs are collected first.

### HTML

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Checks tag balance using a stack with awareness of void elements and
  optional-end-tag elements.
- Detects duplicate attributes within a tag.
- Detects duplicate non-empty `id` values.
- Detects unresolved `href="#id"` and `for="id"` references.
- Rejects unclosed comments, declarations and tags.
- Skips `script` and `style` bodies until their closing tags.
- Understands self-closing syntax.

**Limits:**

- Does not require `<!doctype>`, `<html>`, `<head>` or `<body>`.
- Does not validate attribute values, ARIA, CSS or JavaScript.
- Does not enforce element nesting or placement rules.
- Tag and attribute names are case-insensitive.
- Optional-end-tag elements are popped when their parent closes.

### CSS

**Error style:** one prefixed first error `CSS: line N: ...`.

**Checks:**

- Strips `/* ... */` comments and reports unclosed comments.
- Validates quoted strings with escapes and rejects unescaped newlines.
- Verifies balanced `()`, `[]` and `{}` delimiters and rejects empty selector
  blocks.
- Requires declarations to have `property: value` form with a valid property
  name and non-empty value inside blocks.
- Accepts `@`-prefixed statements as at-rules.

**Limits:**

- Single first error only.
- Does not validate selectors, property values, at-rule preludes or duplicate
  declarations.
- SCSS variables such as `$var: red;` are rejected as invalid property names.
- `//` line comments are not stripped.
- Unquoted `url(data:...;base64,...)` data can be split at semicolons.
- Intended as a practical CSS sanity check, not a SCSS or LESS compiler.

## Documents

### Markdown

**Error style:** multiple errors, mostly `line N: ...`, plus a final
`missing level-1 heading (use '# Title')` when applicable.

**Checks:**

- Requires at least one level-1 ATX heading with non-empty text.
- Rejects ATX headings without a space after `#` characters and headings with
  more than six `#` characters.
- Rejects heading level jumps greater than one and duplicate heading anchors
  computed with `slugify`.
- Recognizes fenced code blocks opened by three or more backticks or tildes,
  requires a matching closing fence and ignores content inside fences.
- Rejects unclosed inline code spans and unclosed emphasis markers for `*`,
  `**`, `_`, `__` and `~~` markers across a paragraph.
- Ignores intraword underscores, `*` list bullets and thematic breaks when
  scanning emphasis.
- Recognizes GitHub-style pipe tables, checks consistent column counts and
  requires a delimiter row after the header.
- Recognizes link reference definitions and footnotes, rejects duplicate
  definitions, reports unresolved references and reports unused definitions.
- Recognizes YAML front matter only when the first line is exactly `---` and a
  later line is `---` or `...`; front matter content is skipped.
- Flags control characters other than tab on a line.

**Limits:**

- Requires a level-1 heading, which is stricter than CommonMark.
- Emphasis detection uses marker parity and is not a full CommonMark inline
  parser; it can produce false positives or false negatives around complex
  emphasis.
- Indented code blocks are not recognized.
- Setext headings and shortcut reference links are not supported.
- Table detection requires a leading pipe at column zero.
- Unused definition error order is not guaranteed because definitions are
  stored in a hash map.
- Front matter requires a closing marker; an unclosed opening `---` is treated
  as a thematic break without a dedicated error.
- `headings` and `heading_slugs` share the backtick/tilde fence and front
  matter rules and do not report errors.

### reStructuredText

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Collects hyperlink targets `.. _label:` with normalized labels (whitespace
  collapsed, ASCII lowercased) and reports duplicate labels.
- Resolves `:ref:` roles and trailing-underscore references (`name_`) against
  collected labels.
- Checks that title adornment lines of two or more repeated punctuation
  characters are at least as wide as the preceding title line.

**Limits:**

- Does not validate directives, roles, lists, tables, field lists or section
  hierarchy.
- Overlines are not matched with underlines.
- Any prose word ending in `_` may be treated as a reference.
- Skipped lines include directives and lines following adornments, which can
  hide some title checks.

### AsciiDoc

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Collects anchors from `[[id]]`, `[[id,text]]` and line-leading `[#id]` and
  reports duplicate anchors.
- Resolves `<<target>>` and `xref:target[...]` references against anchors.
- Tracks delimited blocks using a stack: `|===` tables and lines of four or
  more identical characters from `- . * _ + / =`. Reports unclosed blocks with
  their opening line.
- Skips content inside `////` comment blocks for delimiter scanning.

**Limits:**

- Does not validate headings, lists, attribute entries, includes or macros.
- Anchors and references are still collected inside comment blocks and
  delimited code/listing blocks, which can produce extra errors.
- Delimiters other than `|===` must match the exact full delimiter string.
- Only `////` exactly triggers comment block skipping.

### Org

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Tracks `#+begin_<name>` and `#+end_<name>` blocks case-insensitively and
  reports empty names, mismatched ends, ends without a begin and unclosed
  blocks.
- Collects anchors from `#+name:`, `:custom_id:` and `<<target>>` and reports
  duplicates.
- Resolves internal links `[[#id][description]]` against collected anchors.

**Limits:**

- Does not validate headings, TODO keywords, property drawers, tables,
  timestamps or source block contents.
- External file links and URLs are ignored.
- Anchor names and link targets are case-sensitive.
- Parsing is line-based; markers inside example or verbatim blocks are still
  interpreted.

### TeX

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Skips `%` comments and escaped characters.
- Tracks `\begin{env}` and `\end{env}` pairs and reports mismatches, unmatched
  ends and unclosed environments.
- Checks overall `{` and `}` balance.
- Collects `\label{...}` values, rejects duplicates and resolves references
  from `\ref`, `\eqref`, `\pageref`, `\autoref`, `\vref`, `\cref`, `\Cref` and
  `\nameref` including their starred forms.
- Rejects empty label and reference names.

**Limits:**

- Does not validate document classes, packages, citations, `\input`/`\include`,
  macro definitions or math syntax.
- Does not recognize `\hyperref[label]` references or comma lists inside a
  single reference command; `\cref{a,b}` is checked as one label.
- No verbatim environment awareness.
- Label names are case-sensitive.

### Typst

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Checks double-quoted strings, escapes and multiline strings.
- Skips `//` line comments and non-nested `/* ... */` block comments.
- Verifies balanced `()`, `[]` and `{}` delimiters with mismatch locations.
- Collects `<label>` definitions, reports duplicates and resolves `@label`
  references.
- Trims trailing punctuation from reference names and ignores references
  preceded by alphanumeric characters or a dot.

**Limits:**

- Does not parse Typst markup, headings, math, code semantics or modules.
- Does not recognize raw backtick blocks, so brackets, quotes and labels inside
  raw text are still scanned.
- Any text matching `<identifier>` can be treated as a label.
- Block comments do not nest.

### Plain text

**Error style:** one `line N: control character` error per offending line.

**Checks:**

- Flags any control character other than tab on any line.
- Accepts empty files and CRLF line endings (because `str::lines` strips CRLF).

**Limits:**

- Does not check line length, trailing whitespace, encoding or missing final
  newline.
- Zero-width and other Unicode format characters are not control characters
  and are not flagged.
- A lone carriage return inside a line is flagged.

## Build, media and localization

### gettext PO

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Parses blank-line-delimited entries with `#` comments and keywords
  `msgctxt`, `msgid`, `msgid_plural`, `msgstr` and `msgstr[N]`.
- Supports quoted string continuation lines and escapes `\n`, `\t`, `\r`, `\\`
  and `\"`.
- Rejects unknown keywords, duplicate keywords within an entry and duplicate
  messages keyed by `(msgctxt, msgid)`.
- Requires `msgstr` for singular entries and contiguous `msgstr[N]` indices
  starting at 0 with at least two forms for plural entries.
- Checks placeholder-set equality between source and translation forms.

**Limits:**

- Does not validate PO headers, `Plural-Forms`, charset or language fields.
- Comments, including fuzzy and obsolete markers, are skipped without semantic
  checks.
- Placeholder comparison uses exact format specifiers as a set; named
  placeholders can collapse to the same token and repetitions or order are not
  checked.
- Unknown escape sequences are accepted without the backslash.
- Text after a closing quote on the same line is ignored.

### BibTeX

**Error style:** one prefixed first error `BibTeX: line N: ...`.

**Checks:**

- Parses `@type{...}` and `@type(...)` entries with balanced braces or
  parentheses.
- Skips `comment`, `string` and `preamble` entries as balanced blobs.
- Validates citation keys: non-empty, without `{}()="` or whitespace, and
  unique (case-sensitive exact strings).
- Validates comma-separated `field = value` pairs, reports duplicate fields
  (lowercased field names) and supports braced, quoted, bare identifier and
  concatenated values.

**Limits:**

- Does not validate entry types, required fields or field value semantics.
- Does not expand `@string` macros, resolve crossrefs or check citations.
- Backslash escapes are not handled inside balanced/quoted parsing.
- Reports only the first error.

### Dockerfile

**Error style:** multiple `line N: ...` errors using the first line of the
logical instruction, plus `Dockerfile has no FROM instruction` when applicable.

**Checks:**

- Joins backslash continuation lines, skips blank lines and `#` comment lines.
- Requires the instruction to be one of the recognized Dockerfile
  instructions.
- Requires at least one `FROM` instruction and rejects non-`FROM`, non-`ARG`
  and non-`ONBUILD` instructions before the first `FROM`.
- Requires an image after `FROM`, an alias after `AS` and rejects duplicate
  stage aliases (case-insensitive).
- Checks `COPY --from=` and `ADD --from=` references against prior stage
  indices or names.

**Limits:**

- Does not validate instruction argument syntax, flags, JSON/shell forms,
  heredocs, variable expansion or parser directives.
- Inline `#` comments are not stripped from instructions.
- A blank line after a trailing backslash ends the continued instruction.
- Backslash continuation detection is naive and not quote-aware.
- Reports only a missing `FROM` error once and accumulates the other structural
  errors.

### Unified diff

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Validates hunk headers of the form `@@ -a[,b] +c[,d] @@`.
- Checks that hunk body lines start with a space, `-`, `+` or `\`.
- Tracks declared old and new line counts and reports excess lines or
  unfulfilled counts at end of input.

**Limits:**

- Does not validate `---`, `+++`, `diff --git`, `index` or file path headers.
- Does not check hunk ordering, range consistency or actual patch application.
- Arbitrary text without hunk headers produces no errors.
- An empty line inside a hunk is an error; a blank context line needs a leading
  space.
- Once declared counts reach zero, extra body-looking lines may be ignored as
  outside-hunk text.

### SRT

**Error style:** multiple `line N: ...` errors.

**Checks:**

- Parses blank-line-separated subtitle blocks with a numeric index expected to
  start at 1 and increase sequentially.
- Requires a timing line containing `-->` in the format `HH:MM:SS,mmm` (dot is
  also accepted as millisecond separator).
- Requires start time earlier than end time and start times non-decreasing
  across subtitles.
- Requires at least one non-blank text line per subtitle.

**Limits:**

- Does not check overlap between the previous end and the next start.
- Does not validate subtitle text markup, styling or positioning.
- Trailing tokens after the end timestamp (such as coordinates) are ignored.
- After an unexpected index, the expected index resets to the found value plus
  one, so one gap reports only one error.
- Empty files are accepted.

### WebVTT

**Error style:** `missing WEBVTT header` for empty input or `line 1: missing WEBVTT header` for a wrong header; other errors use `line N: ...`.

**Checks:**

- Requires the first non-blank line to start with `WEBVTT` (case-sensitive).
- Treats non-blank lines after the header until the first blank line as header
  metadata.
- Skips `NOTE`, `STYLE` and `REGION` blocks until a blank line.
- Accepts an optional cue identifier followed by a timing line.
- Validates timing with dot milliseconds, either `MM:SS.mmm` or `HH:MM:SS.mmm`,
  start earlier than end and non-decreasing cue starts.

**Limits:**

- Does not require cue payload text.
- Does not validate cue identifiers, settings, style or region contents or
  header metadata.
- Start time equality between consecutive cues is allowed.
- If there is no blank line after the header, all subsequent non-blank lines
  are consumed as header metadata.
- `NOTE` followed by a tab rather than a space is not recognized as a note
  block.

### iCalendar

**Error style:** multiple `line N: ...` errors, plus `missing VCALENDAR component` when no calendar is present.

**Checks:**

- Unfolds continuation lines starting with a space or tab and strips CR.
- Validates property syntax (name, parameters, colon) and rejects empty or
  invalid property names and parameters.
- Tracks `BEGIN` and `END` components case-insensitively and reports empty
  names, mismatched ends, properties outside components and unclosed
  components.
- Requires `VCALENDAR` with `VERSION` and `PRODID`, with `VERSION` equal to
  `2.0` and non-empty `PRODID`.
- Requires per-component properties: `UID`, `DTSTAMP`, `DTSTART` for events;
  `UID` and `DTSTAMP` for todos and journals; `ACTION` and `TRIGGER` for
  alarms; `TZID` for time zones.
- Requires non-empty globally unique `UID` values and UTC `DTSTAMP` values
  (with `Z`).
- Validates date and date-time syntax for `DTSTART`, `DTEND`, `DUE`, `CREATED`
  and `LAST-MODIFIED`, including ranges for month, day, hour, minute and
  second.

**Limits:**

- Does not validate real calendar dates beyond field ranges.
- Does not validate ordering between `DTSTART`, `DTEND` or `DTSTAMP`.
- Does not validate `RRULE`, `TZID`, `ATTENDEE`, `ORGANIZER`, alarm values or
  text escapes.
- Parameter parsing does not respect quotes, so quoted values containing `;`
  are rejected.
- Direct custom properties in `VCALENDAR` outside the allowed list are
  rejected.
- Required-property errors are attributed to the `END` line.

## Query and schema languages

### GraphQL

**Error style:** one prefixed first error `GraphQL: line N: ...`.

**Checks:**

- Lexes comments, names, numbers, strings, block strings, punctuation and
  variable markers.
- Parses executable definitions: operations (`query`, `mutation`,
  `subscription`), shorthand selection sets, fragments, variable definitions,
  named fragments and inline fragments.
- Parses type system definitions: `type`, `interface`, `input`, `enum`,
  `scalar`, `union`, `schema`, `directive` and `extend`.
- Rejects duplicate operations, fragments, type definitions, fields in a
  field list, enum values, arguments and variables.
- Rejects undefined fragment spreads.
- Validates selection sets, argument lists, values, lists and objects.

**Limits:**

- Does not resolve types, fields or directives against a schema.
- Does not detect fragment cycles or check variable usage.
- Numbers are lexed permissively.
- Strings may contain raw newlines.
- Some keywords and extensions are parsed with relaxed rules, such as missing
  field types in `type` definitions and repeated `true`, `false` and `null`
  enum values.
- Reports only the first error, except fragment resolution runs after parsing.

### SQL

**Error style:** one prefixed first error `SQL: line N: ...`.

**Checks:**

- Lexes `--` comments, nested `/* ... */` comments, quoted strings and
  identifiers, bracket identifiers, words and punctuation.
- Splits statements on semicolons outside parentheses and brackets.
- Verifies balanced `()` and `[]` delimiters.
- Requires each statement to start with a recognized statement keyword.
- Requires `SELECT` to have a projection expression and, when `FROM` is
  present, a table expression after it.

**Limits:**

- Does not parse SQL grammar, clauses, expressions, joins or dialect syntax.
- Does not validate identifiers, tables, columns or types.
- Tracks only `()` and `[]`, not `{}`.
- Only checks the first token and a few `SELECT`/`FROM` conditions; other
  statements are accepted once their first keyword is recognized.
- Semicolons are optional for the final statement.

### Protocol Buffers

**Error style:** one prefixed first error `protobuf: line N: ...` (note the
lowercase prefix).

**Checks:**

- Lexes comments, strings, numbers, identifiers and punctuation.
- Parses `syntax = "proto2"` or `"proto3"`, `edition`, `package`, `import`,
  `option`, `message`, `enum`, `service`, `extend` and `oneof` declarations.
- Tracks nested type scopes and rejects duplicate type names, fields, enum
  value names and RPC method names.
- Validates field numbers: must be in range `1..=536870911` and not in the
  reserved range `19000..=19999`.
- Rejects duplicate field numbers within a message, oneof or extend block.
- Rejects `required` fields in proto3 messages.
- Requires the first enum value in proto3 to be zero.
- Parses `map<key, value>` types and RPC request/response types.

**Limits:**

- Does not resolve message, enum, service or type references.
- Does not validate imports, packages, reserved ranges or option contents.
- Does not validate `edition` values or apply edition semantics.
- Does not validate map key types, field options or RPC streaming limits.
- Duplicate enum numeric values are not checked.
- `syntax` may appear after other declarations; earlier declarations use
  proto2-style defaults.
- Reports only the first error.

## Choosing a validator

Use the format reference above to set expectations:

- Use the structured validators (OpenAPI, AsyncAPI, JSON Schema) for contract
  sanity checks and local `$ref` verification, not for full schema compilation.
- Use JSON, JSONC, JSON5, TOML, YAML and JSON Lines for parse-level feedback;
  their parsers are deliberately lightweight.
- Use Markdown, reStructuredText, AsciiDoc, Org, TeX and Typst for document
  hygiene and local reference checks.
- Use Dockerfile, unified diff, SRT, WebVTT and iCalendar for structural checks
  before handing files to downstream tools.
- Use GraphQL, SQL and Protocol Buffers for lexical and local structural
  checks; they do not replace full compilers or schema validators.
