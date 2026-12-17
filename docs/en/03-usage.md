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
matching logic; messages may improve between patch releases. If you need
structured diagnostics, map the format-specific prefixes or line patterns you
care about in your own wrapper.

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

## Link extraction helpers

Pure link helpers are exported from `reviewers::formats::links`:

```rust
use reviewers::DocFormat;
use reviewers::formats::links::{Link, anchors, extract, is_external, split_anchor};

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
Typst `<label>`. Other formats return an empty set.

`is_external(target)` recognizes `http://`, `https://`, `mailto:`, `tel:`,
`ftp:`, `//`, `data:`, `javascript:` and `blob:` case-insensitively.
`split_anchor(target)` returns `(path, Option<anchor>)`, dropping query
strings from both parts.

## Markdown helpers

Two helpers are exported from `reviewers::formats::md`:

```rust
use reviewers::formats::md::{heading_slugs, slugify};

fn main() {
    assert_eq!(slugify("Hello, World!"), "hello-world");
    assert_eq!(slugify("  Multiple   spaces  "), "multiple-spaces");

    let slugs = heading_slugs("# Overview\n## Usage\n## Usage\n");
    assert!(slugs.contains("overview"));
    assert!(slugs.contains("usage"));
    assert!(slugs.contains("usage-1"));
}
```

`slugify` lowercases ASCII alphanumeric characters and collapses whitespace,
hyphens and underscores into a single hyphen. Punctuation and non-ASCII
characters are dropped.

`heading_slugs` scans ATX headings (`#` through `######`), ignores lines inside
triple-backtick fences, skips empty titles and appends `-1`, `-2` and so on to
duplicate headings. It returns a `HashSet<String>`, so iteration order is not
defined.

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
