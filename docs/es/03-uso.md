# Uso

## Flujo básico

1. Obtené el texto del documento desde donde lo lea tu aplicación.
2. Elegí un `DocFormat`, ya sea desde una ruta con `detect_format` o desde un
   nombre provisto por el usuario con `parse_format`.
3. Llamá a `validate(format, &text)`.
4. Usá el `Vec<String>` devuelto: si está vacío, no se detectaron problemas.

La librería nunca abre archivos ni accede a la red. Leer el archivo,
decodificarlo a UTF-8 y reportar los resultados es responsabilidad de quien la
usa.

## Validar una cadena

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

El mismo patrón funciona para todos los formatos:

```rust
use reviewers::{DocFormat, validate};

fn main() {
    let markdown = "# Title\n\nSome **bold** text.\n";
    assert!(validate(DocFormat::Markdown, markdown).is_empty());
}
```

## Validar un archivo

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

Cuando `detect_format` devuelve `None`, la extensión de la ruta es desconocida
o el archivo no tiene extensión. En ese caso, quien llama puede pedirle al
usuario un nombre de formato y pasarlo a `parse_format`.

## Detectar formatos desde rutas

`detect_format` revisa primero los nombres de archivo conocidos y después la
extensión, con comparación ASCII sin distinguir mayúsculas. El orden de
`DocFormat::ALL` determina la precedencia.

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

Los nombres especiales tienen precedencia sobre las extensiones genéricas. Por
ejemplo, `openapi.yaml` se detecta como OpenAPI y no como YAML, y
`config.schema.json` se detecta como JSON Schema y no como JSON. Consultá la
[referencia de formatos](05-formatos.md) para ver la lista completa de nombres
especiales y extensiones.

## Parsear nombres de formato

Usá `parse_format` para argumentos de línea de comandos o valores de
configuración. Acepta nombres canónicos y alias, y no distingue mayúsculas
ASCII. No elimina espacios al principio ni al final.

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

## Inspeccionar metadatos de formato

Cada formato expone su nombre canónico, sus extensiones y su comparador de
rutas:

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

`as_str` resulta útil al imprimir el formato elegido o al construir un selector
de formato. `extensions` devuelve las extensiones reconocidas para el formato.
`matches_path` indica si una ruta coincide con un nombre especial o con una
extensión.

## Manejar los resultados de validación

Los mensajes son cadenas planas y pueden mostrarse directamente o con el
nombre del archivo como prefijo:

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

Algunos validadores se detienen en el primer error de sintaxis y devuelven un
solo mensaje con el nombre del formato como prefijo, por ejemplo
`JSON: line 2: ...`, `TOML: line 1: ...` o `HCL: ...`. Otros acumulan varios
errores estructurales con número de línea, como Markdown, HTML, Dockerfile o
iCalendar.

No interpretes el texto de los mensajes como un formato máquina estable salvo
que controles la lógica de coincidencia; los mensajes pueden mejorar entre
versiones de parche. Para procesar líneas usá `validate_diagnostics`, que
devuelve valores `Diagnostic` con el `message` original y una `line` opcional
(base 1) parseada por la librería:

```rust
use reviewers::{DocFormat, validate_diagnostics};

fn main() {
    let diagnostics = validate_diagnostics(DocFormat::Markdown, "# Title\n\n```\n");
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].line, Some(3));
    assert!(diagnostics[0].message.contains("unclosed fenced code block"));
}
```

`validate` sigue devolviendo `Vec<String>` por compatibilidad; ambas funciones
son puras y no realizan IO.

## Especificaciones estructuradas

Los validadores de OpenAPI, AsyncAPI y JSON Schema aceptan JSON o YAML porque
usan un cargador estructurado compartido: primero JSON estricto y después el
subconjunto YAML incorporado. Validan la forma del documento, nodos de esquema
seleccionados y punteros `$ref` locales dentro del mismo documento.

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

Las referencias externas (las que no empiezan con `#`) se ignoran. Las
referencias internas se comprueban para ver si existen, pero el esquema
referenciado no se resuelve ni se sustituye durante la validación.

## Validación de instancias JSON Schema

`validate_instance(schema, instance)` valida un documento JSON estricto contra
un subconjunto de JSON Schema. El texto del esquema puede ser JSON o YAML (a
través del cargador estructurado compartido); el texto de la instancia debe ser
JSON estricto. Devuelve `Result<Vec<String>, InstanceError>` para que quien
llama distinga fallos de parseo (`InstanceError::Schema` o
`InstanceError::Instance`) de errores de validación.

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

Las palabras clave soportadas son `type`, `required`, `properties`,
`additionalProperties: false`, `items`, `enum`, `const`, `minLength`,
`maxLength`, `minimum` y `maximum`, además de esquemas booleanos (`true` acepta
cualquier valor y `false` rechaza todos). Los errores usan rutas `$`, `$.key` y
`$[index]`. Las referencias (`$ref`) y `pattern`/`format` no se evalúan.

## Helpers de extracción de enlaces

Los helpers puros de enlaces se exportan desde `reviewers::formats::links`:

```rust
use reviewers::DocFormat;
use reviewers::formats::links::{
    Link, anchors, extract, is_external, split_anchor, supports_anchors,
};

fn main() {
    let markdown = "[guía](docs/guia.md#intro) y [web](https://example.com)";
    let links = extract(DocFormat::Markdown, markdown);
    assert_eq!(links.len(), 2);
    assert_eq!(
        Link { line: 1, target: "docs/guia.md#intro".to_string() },
        links[0]
    );
    assert!(is_external(&links[1].target));
    assert_eq!(
        split_anchor(&links[0].target),
        ("docs/guia.md".to_string(), Some("intro".to_string()))
    );

    let html = "<a id=\"main\" href=\"#main\">main</a>";
    assert!(anchors(DocFormat::Html, html).contains("main"));
    assert!(supports_anchors(DocFormat::Markdown));
}
```

`extract(format, text)` devuelve `Vec<Link>` en orden de aparición; cada `Link`
tiene `line` (base 1) y `target`:

- Markdown: enlaces inline y definiciones de referencia (se ignoran front
  matter, fences y código inline).
- HTML: `href`/`src` (se ignoran comentarios, declaraciones y `script`/`style`
  raw).
- CSS: `url(...)` y `@import` (se ignoran comentarios, cadenas y `url(#...)` de
  solo fragmento).
- SVG/XML: `href`, `xlink:href` (cualquier `*:href`) y `src`.
- reStructuredText: hipervínculos embebidos, directivas image/figure/include,
  destinos independientes, referencias internas y roles Sphinx
  `:doc:`/`:download:`.
- AsciiDoc: macros `link:`, `xref:`, `<<target>>`, `image::`/`image:` e
  `include::`.
- Org: enlaces `[[target]]` a archivos, URLs, custom IDs y titulares.
- TeX: `\href`, `\url`, `\nolinkurl`, `\includegraphics`, `\input`,
  `\include`, `\lstinputlisting`, `\verbatiminput`, `\hyperref`,
  `\hyperlink` y referencias a etiquetas.
- Typst: `#link`, `#image`, `#include`, `#import` (se omiten imports de
  paquetes que empiezan con `@`), `#read`, `#bibliography`, `#ref(<label>)` y
  `@label`.
- BibTeX: campos `url` y `file`, y `\url{...}` dentro de valores de campos.
- Protocol Buffers: rutas de `import` (incluidos `public` y `weak`).
- OpenAPI, AsyncAPI, JSON Schema, JSON, JSONC, JSON5, JSON Lines y YAML:
  destinos `$ref` sin fragmento.
- iCalendar: propiedades `URL`, `SOURCE`, `ATTACH`, `IMAGE` y `CONFERENCE`.

Los demás formatos devuelven un vector vacío.

`anchors(format, text)` devuelve un `HashSet<String>` de anclas del mismo
archivo: slugs de encabezados Markdown, `id` y `<a name>` de HTML, `id` de
SVG/XML, etiquetas explícitas y slugs de encabezado RST, anclas explícitas e
IDs de encabezado AsciiDoc, nombres/custom IDs/IDs/destinos de radio/titulares
Org, `\label`/`\hypertarget` TeX y `<label>` Typst. Los demás formatos
devuelven un conjunto vacío. `supports_anchors(format)` indica si el formato
pertenece a esa lista, para que quien resuelva enlaces entre archivos distinga
formatos sin soporte de archivos que simplemente no tienen anclas.

`is_external(target)` reconoce `http://`, `https://`, `mailto:`, `tel:`,
`ftp:`, `//`, `data:`, `javascript:` y `blob:` sin distinguir mayúsculas.
`split_anchor(target)` devuelve `(path, Option<anchor>)`, quitando las cadenas
de consulta de ambas partes.

## Helpers de imports

Los helpers puros de imports JavaScript/TypeScript se exportan desde
`reviewers::imports`:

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

`extract(source)` devuelve `Import { line, specifier, kind }` en orden de
aparición. Reconoce `import`, `export ... from`, `require()` e `import()`
dinámico; ignora comentarios, contenido de strings/regex, accesos miembro y
template literals con `${...}`. `is_supported(path)` acepta `.js`, `.jsx`,
`.mjs`, `.cjs`, `.ts`, `.tsx`, `.mts` y `.cts`; `is_relative` e `is_external`
clasifican especificadores; `resolve(from_file, specifier, exists)` prueba
rutas exactas, `SOURCE_EXTENSIONS`, reemplazos TypeScript para extensiones
JavaScript y fallbacks `index.*` sin tocar el sistema de archivos.

## Helpers de Markdown

Los helpers de índice Markdown se exportan desde `reviewers::formats::md`:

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

`slugify` pasa a minúsculas los caracteres alfanuméricos ASCII y colapsa
espacios, guiones y guiones bajos en un solo guion. La puntuación y los
caracteres no ASCII se descartan.

`headings` recorre encabezados ATX (`#` a `######`) y devuelve el nivel, título
y slug único de cada uno en orden de aparición. Omite el front matter YAML, los
bloques cercados con comillas invertidas o tildes (incluidas cercas de más de
tres caracteres) y los títulos vacíos, y agrega `-1`, `-2`, etcétera a los
encabezados duplicados. `heading_slugs` devuelve los mismos slugs como un
`HashSet<String>` sin orden.

## Validación de changelogs

`reviewers::changelog::validate(text)` comprueba la forma de Keep a Changelog:

```rust
use reviewers::changelog::validate;

fn main() {
    let report = validate("# Changelog\n\n## [Unreleased]\n\n### Added\n\n- item\n");
    assert!(report.is_valid());
    assert_eq!(report.versions[0].version, "Unreleased");
    assert_eq!(report.versions[0].date, None);
}
```

Devuelve un `Report` con entradas `Version` parseadas (`version` y `date`
opcional) y errores legibles (`missing '# Changelog' title`, fechas ausentes o
inválidas, secciones de cambio desconocidas). Los bloques de código con fence se
ignoran y `## Unreleased` no requiere fecha.

## Validación de EditorConfig

`reviewers::editorconfig::validate(text)` comprueba la estructura y los valores
comunes de un archivo `.editorconfig`:

```rust
use reviewers::editorconfig::validate;

fn main() {
    let report = validate("root = true\n\n[*]\nindent_style = space\nindent_size = 4\n");
    assert!(report.is_valid());
    assert_eq!(report.sections, 1);
}
```

Devuelve un `Report` con `sections` y `errors` con prefijo de línea (además de
`Report::is_valid()`). El chequeo valida `root = true` antes de cualquier
sección, cabeceras `[nombre]`, propiedades `clave = valor` dentro de secciones
y valores conocidos para `indent_style`, `end_of_line`, `charset`,
`trim_trailing_whitespace`, `insert_final_newline`, `indent_size`,
`max_line_length` y `tab_width`.

## Higiene de archivos y claves dotenv

`hygiene::check` inspecciona texto plano buscando BOM, finales de línea CRLF,
espacios o tabulaciones finales, falta de salto de línea final y líneas largas.
`check_file` y `check_files` asocian el resultado a rutas de archivo para
chequeos orientados a archivos sin realizar IO:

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

Usá `allow_crlf: true` en `Options` para aceptar finales de línea CRLF.

`formats::env` extrae asignaciones y claves dotenv sin exponer valores:

```rust
use reviewers::formats::env::{entries, keys};

fn main() {
    let source = "# comment\nAPI_URL=https://example.com\nexport DEBUG=true\nMULTI=\"one\ntwo\"\n";
    assert_eq!(entries(source).len(), 3);
    assert_eq!(keys(source), vec!["API_URL", "DEBUG", "MULTI"]);
}
```

## Contar líneas de código y comentarios

`counts::count` clasifica cada línea como código, comentario o vacía usando
tokens de comentario provistos por quien llama:

```rust
use reviewers::{CommentSyntax, count};

fn main() {
    let source = "# nota\nfn main() {\n    let s = \"# no es comentario\";\n}\n";
    let counts = count(source, CommentSyntax::lines(&["#"]));
    assert_eq!(counts.code, 3);
    assert_eq!(counts.comments, 1);
    assert_eq!(counts.blank, 0);
}
```

Para lenguajes con comentarios de bloque, pasá el par y encadená `.nested()`
cuando los bloques se anidan:

```rust
use reviewers::{CommentSyntax, count};

fn main() {
    let syntax = CommentSyntax::new(&["//"], Some(("/*", "*/"))).nested();
    let counts = count("/* outer /* inner */ */\nlet x = 1;\n", syntax);
    assert_eq!(counts.comments, 1);
    assert_eq!(counts.code, 1);
}
```

El helper no conoce nombres de lenguajes, extensiones ni archivos; detectá el
lenguaje y elegí sus tokens en la aplicación. Las cadenas delimitadas por `'`,
`"` o backtick se omiten antes de buscar marcadores de comentario.

## Índice, notas de changelog y semver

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

Los globs de sección de EditorConfig se pueden comparar sin leer archivos:

```rust
use reviewers::editorconfig;

assert!(editorconfig::matches("**/*.rs", "src/main.rs"));
assert!(editorconfig::glob_matches("*.{rs,py}", "main.py"));
```

## Ejemplos ejecutables

El repositorio incluye dos ejemplos:

```bash
cargo run --example validate_file -- README.md
cargo run --example validate_file -- config.toml toml
cargo run --example markdown_slugs
```

`validate_file` recibe una ruta y un nombre de formato explícito opcional. Sale
con código 0 cuando el documento es válido, 1 cuando se encuentran errores de
validación y 2 ante errores de uso o de entrada/salida.

## Errores comunes

- `parse_format` no distingue mayúsculas pero no recorta espacios; recortá la
  entrada del usuario por tu cuenta.
- `detect_format` depende de la cadena de ruta; no inspecciona el contenido ni
  la línea shebang.
- `validate` no lee el archivo, no resuelve importaciones ni sigue referencias
  externas.
- La validación de Markdown exige un encabezado de nivel 1 (`# Title`) con
  texto no vacío.
- Algunos validadores implementan un subconjunto simplificado de su lenguaje.
  Por ejemplo, el parser YAML soporta un subconjunto práctico de YAML y las
  comprobaciones de GraphQL y Protocol Buffers validan estructura y referencias
  locales en lugar de semántica completa.
- Los parsers de primer error devuelven solo el primer problema; corregilo y
  volvé a ejecutar hasta que la lista de errores esté vacía.
- Los errores son cadenas en inglés sin niveles de severidad ni rangos de
  bytes.
- Toda la entrada es un `&str` UTF-8; la decodificación y el manejo de BOM son
  responsabilidad de quien llama. `validate` elimina un único BOM U+FEFF al
  inicio del texto.

## Próximos pasos

- Leé la [referencia de la API](04-api.md) para conocer cada tipo y función.
- Revisá la [referencia de formatos](05-formatos.md) para entender qué valida
  cada formato y qué limitaciones aplican.
