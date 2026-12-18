# Usage

## Basic workflow

1. Obtain the document text from wherever your application reads it.
2. Choose a `DocFormat`, either from a file path with `detect_format` or from a
   user-provided name with `parse_format`.
3. Call `validate(format, &text)`.
4. Use the returned `Vec<String>`: empty means no problems were detected.

The library never opens files or accesses the network. Reading the file,
decoding it to UTF-8 and reporting results are caller responsibilities.

## Validating a string

```rust
use reviewers::{DocFormat, validate};

fn main() {
    let errors = validate(DocFormat::Json, r#"{"name": "demo"}"#);
    assert!(errors.is_empty());

    let errors = validate(DocFormat::Json, r#"{"name": }"#);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].starts_with("JSON:"));
}
```

The same pattern works for every format:

```rust
use reviewers::{DocFormat, validate};

fn main() {
    let markdown = "# Title\n\nSome **bold** text.\n";
    assert!(validate(DocFormat::Markdown, markdown).is_empty());
}
```

## Validating a file

```rust
use std::fs;
use std::path::Path;

use reviewers::{detect_format, validate};

fn validate_path(path: &Path) -> Result<Vec<String>, std::io::Error> {
    let Some(format) = detect_format(path) else {
        return Ok(Vec::new());
    };
    let text = fs::read_to_string(path)?;
    Ok(validate(format, &text))
}

fn main() -> Result<(), std::io::Error> {
    let path = Path::new("notes.md");
    for error in validate_path(path)? {
        eprintln!("{}: {error}", path.display());
    }
    Ok(())
}
```

When `detect_format` returns `None`, the path extension is unknown or the file
has no extension. In that case a caller may ask the user for a format name and
pass it to `parse_format`.

## Detecting formats from paths

`detect_format` checks well-known filenames first and then the file extension,
using ASCII case-insensitive matching. `DocFormat::ALL` order determines
precedence.

```rust
use std::path::Path;

use reviewers::{DocFormat, detect_format};

fn main() {
    assert_eq!(
        detect_format(Path::new("openapi.yaml")),
        Some(DocFormat::OpenApi)
    );
    assert_eq!(
        detect_format(Path::new("user.schema.json")),
        Some(DocFormat::JsonSchema)
    );
    assert_eq!(
        detect_format(Path::new("Cargo.lock")),
        Some(DocFormat::Toml)
    );
    assert_eq!(
        detect_format(Path::new("Dockerfile")),
        Some(DocFormat::Dockerfile)
    );
    assert_eq!(
        detect_format(Path::new(".env.local")),
        Some(DocFormat::Env)
    );
    assert_eq!(
        detect_format(Path::new("notes.txt")),
        Some(DocFormat::Text)
    );
    assert_eq!(detect_format(Path::new("unknown.bin")), None);
}
```

Special names take precedence over generic extensions. For example,
`openapi.yaml` is detected as OpenAPI rather than YAML, and
`config.schema.json` is detected as JSON Schema rather than JSON. See
[Format reference](05-formats.md) for the complete list of special filenames
and extensions.

## Parsing format names

Use `parse_format` for command-line arguments or configuration values. It
accepts canonical names and aliases, and ignores ASCII case. It does not trim
whitespace.

```rust
use reviewers::{DocFormat, parse_format};

fn main() {
    assert_eq!(parse_format("md"), Some(DocFormat::Markdown));
    assert_eq!(parse_format("MD"), Some(DocFormat::Markdown));
    assert_eq!(parse_format("yml"), Some(DocFormat::Yaml));
    assert_eq!(parse_format("dotenv"), Some(DocFormat::Env));
    assert_eq!(parse_format("terraform"), Some(DocFormat::Hcl));
    assert_eq!(parse_format(" md "), None);
    assert_eq!(parse_format("not-a-format"), None);
}
```

## Inspecting format metadata

Every format exposes its canonical name, extensions and path matcher:

```rust
use std::path::Path;

use reviewers::DocFormat;

fn main() {
    assert_eq!(DocFormat::Markdown.as_str(), "md");
    assert!(DocFormat::Markdown.extensions().contains(&"markdown"));
    assert!(DocFormat::Markdown.matches_path(Path::new("README.md")));
    assert_eq!(DocFormat::ALL.len(), 38);
}
```

`as_str` is useful when printing the chosen format or building a format
selector. `extensions` returns the recognized file extensions for the format.
`matches_path` reports whether a path matches either a special filename or an
extension.

## Handling validation results

Messages are plain strings and may be shown directly or prefixed with the file
name:

```rust
use reviewers::{DocFormat, validate};

fn main() {
    let errors = validate(DocFormat::Markdown, "## Missing title\n\nText.\n");
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("level-1 heading"));

    for error in validate(DocFormat::Markdown, "# Title\n") {
        eprintln!("document.md: {error}");
    }
}
```

Some validators stop at the first syntax error and return a single message
prefixed with the format name, such as `JSON: line 2: ...`, `TOML: line 1:
...` or `HCL: ...`. Others collect several structural errors, each with a line
number, such as Markdown, HTML, Dockerfile or iCalendar.

Do not parse message text as a stable machine format unless you control the
matching logic; messages may improve between patch releases. For line-aware
processing use `validate_diagnostics`, which returns `Diagnostic` values with
the original `message` and an optional 1-based `line` parsed by the library:

```rust
use reviewers::{DocFormat, validate_diagnostics};

fn main() {
    let diagnostics = validate_diagnostics(DocFormat::Markdown, "# Title\n\n```\n");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].line, Some(3));
    assert!(diagnostics[0].message.contains("unclosed fenced code block"));
}
```

`validate` keeps returning `Vec<String>` for compatibility; both functions are
pure and perform no IO.

## Structured specifications

OpenAPI, AsyncAPI and JSON Schema validators accept either JSON or YAML
because they parse with a shared structured loader: strict JSON first, then
the built-in YAML subset. They validate the document shape, selected schema
nodes and local `$ref` pointers inside the same document.

```rust
use reviewers::{DocFormat, validate};

fn main() {
    let spec = r#"
openapi: 3.1.0
info:
  title: Sample API
  version: 1.0.0
paths:
  /items:
    get:
      responses:
        "200":
          description: OK
"#;
    let errors = validate(DocFormat::OpenApi, spec);
    assert!(errors.is_empty(), "{errors:?}");
}
```

External references (those not starting with `#`) are ignored. Internal
references are checked for existence, but the referenced schema is not
resolved or substituted during validation.

## JSON Schema instance validation

`validate_instance(schema, instance)` validates a strict JSON document against
a JSON Schema subset. The schema text may be JSON or YAML (through the shared
structured loader); the instance text must be strict JSON. It returns
`Result<Vec<String>, InstanceError>` so callers can distinguish parse failures
(`InstanceError::Schema` or `InstanceError::Instance`) from validation errors.

```rust
use reviewers::validate_instance;

fn main() {
    let schema = r#"{
        "type": "object",
        "required": ["name"],
        "properties": { "name": { "type": "string" } }
    }"#;
    let errors = validate_instance(schema, r#"{"name": 1}"#).expect("parse");
    assert!(errors.iter().any(|error| error.contains("expected type string")));
}
```

Supported keywords are `type`, `required`, `properties`,
`additionalProperties: false`, `items`, `enum`, `const`, `minLength`,
`maxLength`, `minimum` and `maximum`, plus boolean schemas (`true` accepts any
value, `false` rejects every value). Errors use `$`, `$.key` and `$[index]`
paths. References (`$ref`) and `pattern`/`format` are not evaluated.

## Link extraction helpers

Pure link helpers are exported from `reviewers::formats::links`:

```rust
use reviewers::DocFormat;
use reviewers::formats::links::{
    Link, anchors, extract, is_external, split_anchor, supports_anchors,
};

fn main() {
    let markdown = "[guide](docs/guide.md#intro) and [web](https://example.com)";
    let links = extract(DocFormat::Markdown, markdown);
    assert_eq!(links.len(), 2);
    assert_eq!(
        Link { line: 1, target: "docs/guide.md#intro".to_string() },
        links[0]
    );
    assert!(is_external(&links[1].target));
    assert_eq!(
        split_anchor(&links[0].target),
        ("docs/guide.md".to_string(), Some("intro".to_string()))
    );

    let html = "<a id=\"main\" href=\"#main\">main</a>";
    assert!(anchors(DocFormat::Html, html).contains("main"));
    assert!(supports_anchors(DocFormat::Markdown));
}
```

`extract(format, text)` returns `Vec<Link>` in source order, where each `Link`
has a 1-based `line` and a `target`:

- Markdown: inline links and reference definitions (front matter, fences and
  inline code ignored).
- HTML: `href`/`src` (comments, declarations and raw `script`/`style` ignored).
- CSS: `url(...)` and `@import` (comments, strings and fragment-only `url(#...)`
  ignored).
- SVG/XML: `href`, `xlink:href` (any `*:href`) and `src`.
- reStructuredText: embedded hyperlinks, image/figure/include directives,
  standalone targets, same-file references and Sphinx `:doc:`/`:download:`.
- AsciiDoc: `link:`, `xref:`, `<<target>>`, `image::`/`image:` and
  `include::` macros.
- Org: `[[target]]` file, URL, custom-ID and headline links.
- TeX: `\href`, `\url`, `\nolinkurl`, `\includegraphics`, `\input`,
  `\include`, `\lstinputlisting`, `\verbatiminput`, `\hyperref`,
  `\hyperlink` and label references.
- Typst: `#link`, `#image`, `#include`, `#import` (package imports starting
  with `@` skipped), `#read`, `#bibliography`, `#ref(<label>)` and `@label`.
- BibTeX: `url` and `file` fields plus `\url{...}` inside field values.
- Protocol Buffers: `import` paths (including `public` and `weak`).
- OpenAPI, AsyncAPI, JSON Schema, JSON, JSONC, JSON5, JSON Lines and YAML:
  non-fragment `$ref` targets.
- iCalendar: `URL`, `SOURCE`, `ATTACH`, `IMAGE` and `CONFERENCE` properties.

Other formats return an empty vector.

`anchors(format, text)` returns a `HashSet<String>` of same-file anchors:
Markdown heading slugs, HTML `id` and `<a name>`, SVG/XML `id`, RST explicit
labels and heading slugs, AsciiDoc explicit anchors and heading IDs, Org
names/custom IDs/IDs/radio targets/headings, TeX `\label`/`\hypertarget` and
Typst `<label>`. Other formats return an empty set. `supports_anchors(format)`
reports whether the format belongs to that list, so callers that resolve links
across files can distinguish unsupported formats from files with no anchors.

`is_external(target)` recognizes `http://`, `https://`, `mailto:`, `tel:`,
`ftp:`, `//`, `data:`, `javascript:` and `blob:` case-insensitively.
`split_anchor(target)` returns `(path, Option<anchor>)`, dropping query
strings from both parts.

## Import helpers

Pure JavaScript/TypeScript import helpers are exported from `reviewers::imports`:

```rust
use std::path::Path;
use reviewers::imports::{extract, is_external, resolve};

fn main() {
    let source = "import a from \"./a\";\nexport * from \"../b\";\nconst c = require(\"pkg\");";
    let imports = extract(source);
    assert_eq!(imports.len(), 3);
    assert_eq!(imports[0].specifier, "./a");
    assert_eq!(imports[0].line, 1);
    assert!(is_external(&imports[2].specifier));

    let resolved = resolve(Path::new("/project/src/index.ts"), "./a", |path| {
        path == Path::new("/project/src/a.ts")
    });
    assert_eq!(resolved.as_deref(), Some(Path::new("/project/src/a.ts")));
}
```

`extract(source)` returns `Import { line, specifier, kind }` in source order.
It recognizes static `import`, `export ... from`, `require()` and dynamic
`import()`, skipping comments, string/regex contents, member accesses and
template literals with `${...}`. `is_supported(path)` accepts `.js`, `.jsx`,
`.mjs`, `.cjs`, `.ts`, `.tsx`, `.mts` and `.cts`; `is_relative` and
`is_external` classify specifiers; `resolve(from_file, specifier, exists)`
tries exact paths, `SOURCE_EXTENSIONS`, TypeScript replacements for JavaScript
extensions and `index.*` fallbacks without touching the filesystem.

## Markdown helpers

Markdown outline helpers are exported from `reviewers::formats::md`:

```rust
use reviewers::formats::md::{Heading, heading_slugs, headings, slugify};

fn main() {
    assert_eq!(slugify("Hello, World!"), "hello-world");
    assert_eq!(slugify("  Multiple   spaces  "), "multiple-spaces");

    let outline = headings("# Overview\n## Usage\n## Usage\n");
    assert_eq!(
        outline[1],
        Heading {
            level: 2,
            title: "Usage".to_string(),
            slug: "usage".to_string(),
        }
    );
    assert_eq!(outline[2].slug, "usage-1");

    let slugs = heading_slugs("# Overview\n## Usage\n## Usage\n");
    assert!(slugs.contains("overview"));
    assert!(slugs.contains("usage-1"));
}
```

`slugify` lowercases ASCII alphanumeric characters and collapses whitespace,
hyphens and underscores into a single hyphen. Punctuation and non-ASCII
characters are dropped.

`headings` scans ATX headings (`#` through `######`) and returns each heading's
level, title and unique slug in source order. It skips YAML front matter,
backtick and tilde fenced code blocks (including fences longer than three
characters) and empty titles, and appends `-1`, `-2` and so on to duplicate
headings. `heading_slugs` returns the same slugs as an unordered
`HashSet<String>`.

## Changelog validation

`reviewers::changelog::validate(text)` checks the Keep a Changelog shape:

```rust
use reviewers::changelog::validate;

fn main() {
    let report = validate("# Changelog\n\n## [Unreleased]\n\n### Added\n\n- item\n");
    assert!(report.is_valid());
    assert_eq!(report.versions[0].version, "Unreleased");
    assert_eq!(report.versions[0].date, None);
}
```

It returns a `Report` with parsed `Version` entries (`version` and optional
`date`) and human-readable errors (`missing '# Changelog' title`, missing or
invalid dates, unknown change sections). Fenced code blocks are ignored and
`## Unreleased` does not require a date.

## EditorConfig validation

`reviewers::editorconfig::validate(text)` checks the structure and common
property values of an `.editorconfig` file:

```rust
use reviewers::editorconfig::validate;

fn main() {
    let report = validate("root = true\n\n[*]\nindent_style = space\nindent_size = 4\n");
    assert!(report.is_valid());
    assert_eq!(report.sections, 1);
}
```

It returns a `Report` with `sections` and line-prefixed `errors` (and
`Report::is_valid()`). The checker validates `root = true` before any section,
`[name]` headers, `key = value` properties inside sections, and known values
for `indent_style`, `end_of_line`, `charset`, `trim_trailing_whitespace`,
`insert_final_newline`, `indent_size`, `max_line_length` and `tab_width`.

## File hygiene and dotenv keys

`hygiene::check` inspects plain text for BOM, CRLF line endings, trailing
spaces or tabs, a missing final newline and long lines. `check_file` and
`check_files` keep the result associated with file paths for file-oriented
checks without performing IO:

```rust
use reviewers::hygiene;

fn main() {
    let options = hygiene::Options {
        max_line_length: Some(hygiene::DEFAULT_MAX_LINE_LENGTH),
        ..hygiene::Options::default()
    };
    let report = hygiene::check_file("notes.txt", "trailing \r\nline", options);
    assert!(!report.is_valid());
    assert_eq!(report.path, "notes.txt");
    assert!(report.issues.iter().any(|issue| issue.kind == hygiene::IssueKind::Crlf));

    let summary = hygiene::check_files(
        [("a.txt", "clean\n"), ("b.txt", "trailing \n")],
        options,
    );
    assert_eq!(summary.files, 2);
    assert_eq!(summary.invalid_files(), 1);
    assert_eq!(summary.issue_count(), 1);
    assert_eq!(
        summary.invalid().map(|report| report.path.as_str()).collect::<Vec<_>>(),
        vec!["b.txt"]
    );
}
```

Set `allow_crlf: true` in `Options` to accept CRLF line endings.

`formats::env` extracts dotenv assignments and keys without exposing values:

```rust
use reviewers::formats::env::{entries, keys};

fn main() {
    let source = "# comment\nAPI_URL=https://example.com\nexport DEBUG=true\nMULTI=\"one\ntwo\"\n";
    assert_eq!(entries(source).len(), 3);
    assert_eq!(keys(source), vec!["API_URL", "DEBUG", "MULTI"]);
}
```

## Counting code and comment lines

`counts::count` classifies each line as code, comment or blank using comment
tokens supplied by the caller:

```rust
use reviewers::{CommentSyntax, count};

fn main() {
    let source = "# note\nfn main() {\n    let s = \"# not a comment\";\n}\n";
    let counts = count(source, CommentSyntax::lines(&["#"]));
    assert_eq!(counts.code, 3);
    assert_eq!(counts.comments, 1);
    assert_eq!(counts.blank, 0);
}
```

For languages with block comments, pass the pair and chain `.nested()` when
blocks nest:

```rust
use reviewers::{CommentSyntax, count};

fn main() {
    let syntax = CommentSyntax::new(&["//"], Some(("/*", "*/"))).nested();
    let counts = count("/* outer /* inner */ */\nlet x = 1;\n", syntax);
    assert_eq!(counts.comments, 1);
    assert_eq!(counts.code, 1);
}
```

The helper does not know language names, extensions or files; detect the
language and pick its tokens in the application. Strings delimited by `'`, `"`
or backtick are skipped before looking for comment markers.

## Table of contents, changelog notes and semver

```rust
use reviewers::formats::md::{headings, render_toc, toc};
use reviewers::changelog;
use reviewers::semver;

assert_eq!(toc("# Title\n## Part\n"), "- [Title](#title)\n  - [Part](#part)");
let outline = headings("# Title\n## Part\n");
assert_eq!(render_toc(&outline), "- [Title](#title)\n  - [Part](#part)");

let log = "# Changelog\n\n## [1.0.0] - 2026-12-10\n\n### Added\n\n- thing\n";
assert_eq!(changelog::notes(log, "1.0.0").as_deref(), Some("### Added\n\n- thing"));

let version = semver::parse("v1.2.3-rc.1+build").expect("semver");
assert_eq!(version.to_string(), "1.2.3-rc.1+build");
assert!(semver::is_valid("1.2.3"));
```

EditorConfig section globs can be matched without reading files:

```rust
use reviewers::editorconfig;

assert!(editorconfig::matches("**/*.rs", "src/main.rs"));
assert!(editorconfig::glob_matches("*.{rs,py}", "main.py"));
```

## Runnable examples

The repository includes two examples:

```bash
cargo run --example validate_file -- README.md
cargo run --example validate_file -- config.toml toml
cargo run --example markdown_slugs
```

`validate_file` takes a path and an optional explicit format name. It exits
with status 0 when the document is valid, 1 when validation errors are found
and 2 for usage or IO errors.

## Common pitfalls

- `parse_format` is case-insensitive but does not trim; trim user input
  yourself.
- `detect_format` relies on the path string; it does not inspect file contents
  or shebang lines.
- `validate` does not read the file, resolve imports or follow external
  references.
- Markdown validation requires a level-1 heading (`# Title`) with non-empty
  text.
- Some validators implement a simplified subset of their language. For
  example, the YAML parser supports a practical subset of YAML and the
  GraphQL/Protocol Buffers checks validate structure and local references
  rather than full semantics.
- First-error parsers return only the first problem; fix and re-run until the
  error list is empty.
- Errors are English strings without severity levels or byte spans.
- All input is a UTF-8 `&str`; decoding and BOM awareness are handled by the
  caller. A single leading U+FEFF BOM in the text is stripped by `validate`.

## Next steps

- Read the [API reference](04-api.md) for every type and function.
- Check the [format reference](05-formats.md) to understand what each format
  validates and which limitations apply.
