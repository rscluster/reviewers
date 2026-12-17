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
versiones de parche. Si necesitás diagnósticos estructurados, mapeá en tu
propio wrapper los prefijos o patrones de línea que te interesen.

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

## Helpers de extracción de enlaces

Los helpers puros de enlaces se exportan desde `reviewers::formats::links`:

```rust
use reviewers::DocFormat;
use reviewers::formats::links::{Link, anchors, extract, is_external, split_anchor};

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
devuelven un conjunto vacío.

`is_external(target)` reconoce `http://`, `https://`, `mailto:`, `tel:`,
`ftp:`, `//`, `data:`, `javascript:` y `blob:` sin distinguir mayúsculas.
`split_anchor(target)` devuelve `(path, Option<anchor>)`, quitando las cadenas
de consulta de ambas partes.

## Helpers de Markdown

Se exportan dos helpers desde `reviewers::formats::md`:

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

`slugify` pasa a minúsculas los caracteres alfanuméricos ASCII y colapsa
espacios, guiones y guiones bajos en un solo guion. La puntuación y los
caracteres no ASCII se descartan.

`heading_slugs` recorre encabezados ATX (`#` a `######`), ignora las líneas
dentro de bloques cercados por tres comillas invertidas, omite títulos vacíos y
agrega `-1`, `-2`, etcétera a los encabezados duplicados. Devuelve un
`HashSet<String>`, por lo que el orden de iteración no está definido.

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
