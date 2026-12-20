# Referencia de la API

La raíz del crate exporta los módulos `changelog`, `counts`, `editorconfig`,
`formats`, `hygiene`, `imports` y `semver` y reexporta los elementos más
usados:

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

## Elementos públicos

| Elemento | Firma | Descripción |
| --- | --- | --- |
| `DocFormat` | enum | Formatos de documento soportados |
| `DocFormat::ALL` | `&'static [DocFormat]` | Todos los formatos en orden de detección |
| `DocFormat::as_str` | `fn(self) -> &'static str` | Nombre canónico del formato |
| `DocFormat::extensions` | `fn(self) -> &'static [&'static str]` | Extensiones reconocidas |
| `DocFormat::matches_path` | `fn(self, path: &Path) -> bool` | Detección por ruta para un formato |
| `parse_format` | `fn(&str) -> Option<DocFormat>` | Parseo de nombres y alias |
| `detect_format` | `fn(&Path) -> Option<DocFormat>` | Detección por ruta de archivo |
| `validate` | `fn(DocFormat, &str) -> Vec<String>` | Valida el texto de un documento |
| `Diagnostic` | struct | `line: Option<usize>` y `message: String` |
| `validate_diagnostics` | `fn(DocFormat, &str) -> Vec<Diagnostic>` | Valida con metadatos de línea parseados |
| `validate_instance` | `fn(&str, &str) -> Result<Vec<String>, InstanceError>` | Valida una instancia JSON contra un JSON Schema |
| `InstanceError` | enum | Fallo de parseo del esquema o de la instancia |
| `formats::links::Link` | struct | Enlace extraído con `line` y `target` |
| `formats::links::extract` | `fn(DocFormat, &str) -> Vec<Link>` | Extrae enlaces de formatos soportados |
| `formats::links::anchors` | `fn(DocFormat, &str) -> HashSet<String>` | Recolecta anclas del mismo archivo |
| `formats::links::supports_anchors` | `fn(DocFormat) -> bool` | Indica si un formato define anclas |
| `formats::links::is_external` | `fn(&str) -> bool` | Detecta esquemas de URL externos |
| `formats::links::split_anchor` | `fn(&str) -> (String, Option<String>)` | Separa ruta y ancla |
| `imports::Import` | struct | Import extraído con `line`, `specifier` y `kind` |
| `imports::ImportKind` | enum | `Static`, `Export`, `Require`, `Dynamic` |
| `imports::SOURCE_EXTENSIONS` | `&'static [&'static str]` | Extensiones que prueba `resolve` |
| `imports::is_supported` | `fn(&Path) -> bool` | Indica si una ruta es un archivo fuente JS/TS |
| `imports::extract` | `fn(&str) -> Vec<Import>` | Extrae imports del texto fuente |
| `imports::is_relative` | `fn(&str) -> bool` | Indica si un especificador es relativo |
| `imports::is_external` | `fn(&str) -> bool` | Indica si un especificador no es relativo ni absoluto |
| `imports::resolve` | `fn(&Path, &str, impl Fn(&Path) -> bool) -> Option<PathBuf>` | Resuelve un especificador relativo/absoluto mediante un closure del llamador |
| `formats::md::Heading` | struct | `level`, `title` y `slug` de un encabezado |
| `formats::md::validate` | `fn(&str) -> Vec<String>` | Validación de Markdown |
| `formats::md::slugify` | `fn(&str) -> String` | Construye un slug de encabezado |
| `formats::md::headings` | `fn(&str) -> Vec<Heading>` | Índice ordenado de encabezados Markdown |
| `formats::md::heading_slugs` | `fn(&str) -> HashSet<String>` | Anclas únicas de encabezados |
| `formats::md::toc` | `fn(&str) -> String` | Renderiza un índice Markdown |
| `formats::md::render_toc` | `fn(&[Heading]) -> String` | Renderiza un índice desde encabezados |
| `changelog::validate` | `fn(&str) -> Report` | Validación de Keep a Changelog |
| `changelog::notes` | `fn(&str, &str) -> Option<String>` | Extrae el cuerpo de una versión |
| `changelog::Version` | struct | `version` parseada y `date` opcional |
| `changelog::Report` | struct | `versions` y `errors` |
| `editorconfig::validate` | `fn(&str) -> Report` | Validación de EditorConfig |
| `editorconfig::matches` | `fn(&str, &str) -> bool` | Compara un glob de sección con una ruta |
| `editorconfig::glob_matches` | `fn(&str, &str) -> bool` | Compara un glob EditorConfig crudo |
| `editorconfig::Report` | struct | `sections` y `errors` |
| `semver::parse` | `fn(&str) -> Option<Version>` | Parsea SemVer 2.0.0 (`v` inicial opcional) |
| `semver::is_valid` | `fn(&str) -> bool` | Valida una versión semántica |
| `semver::Version` | struct | Versión con `major`, `minor`, `patch`, `pre` y `build` |
| `count` | `fn(&str, CommentSyntax) -> Counts` | Clasifica líneas de código, comentario y vacías |
| `Counts` | struct | Conteos de líneas `code`, `comments` y `blank` |
| `CommentSyntax` | struct | Tokens de línea, par de bloque opcional y anidamiento |
| `CommentSyntax` presets | constantes asociadas | `NONE`, `C_STYLE`, `C_NESTED`, `SLASH`, `HASH`, `DASH`, `HTML`, `PHP`, `LUA`, `HASKELL`, `CMAKE` |
| `hygiene::DEFAULT_MAX_LINE_LENGTH` | `usize` | Límite de longitud de línea por defecto (`120`) |
| `hygiene::check` | `fn(&str, Options) -> Report` | Comprueba BOM, CRLF, espacios finales, newline final y líneas largas |
| `hygiene::check_file` | `fn(&str, &str, Options) -> FileReport` | Comprueba un documento nombrado sin IO |
| `hygiene::check_files` | `fn(I, Options) -> Summary` | Comprueba un lote de pares `(ruta, texto)` sin IO |
| `hygiene::Options` | struct | `max_line_length: Option<usize>` y `allow_crlf: bool` |
| `hygiene::Report` | struct | `issues: Vec<Issue>` e `is_valid()` |
| `hygiene::FileReport` | struct | `path: String`, `issues: Vec<Issue>` e `is_valid()` |
| `hygiene::Summary` | struct | `files: usize`, `results: Vec<FileReport>` y helpers agregados |
| `hygiene::Issue` | struct | `line: usize`, `kind: IssueKind`, `message: String` |
| `hygiene::IssueKind` | enum | `Bom`, `Crlf`, `TrailingWhitespace`, `MissingFinalNewline`, `LongLine`; `as_str()` |
| `formats::env::Entry` | struct | Asignación dotenv con `line` y `key` |
| `formats::env::entries` | `fn(&str) -> Vec<Entry>` | Lista asignaciones dotenv válidas en orden de fuente |
| `formats::env::keys` | `fn(&str) -> Vec<String>` | Claves dotenv únicas en orden de primera aparición |

## DocFormat

`DocFormat` deriva `Debug`, `Clone`, `Copy`, `PartialEq` y `Eq`.

| Variante | `as_str()` |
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

`DocFormat::ALL` lista todas las variantes en este orden:

```text
OpenApi, AsyncApi, JsonSchema, Json, Jsonc, Json5, Jsonl, Toml, Yaml,
Markdown, Svg, Xml, Ini, Properties, Env, Csv, Tsv, Hcl, Kdl, Graphql,
Sql, Proto, Html, Rst, Asciidoc, Org, Tex, Typst, Text, Po, Bib, Diff,
Srt, Vtt, Ics, Css, Dockerfile, Ron
```

El orden importa para `detect_format`: gana el primer formato cuyo
`matches_path` devuelve `true`. Por eso OpenAPI, AsyncAPI y JSON Schema
aparecen antes que JSON y YAML.

### DocFormat::extensions

Devuelve las extensiones de archivo reconocidas por el formato. La comparación
se hace sobre la extensión en minúsculas y sin el punto inicial. Consultá la
tabla de metadatos de detección en la
[referencia de formatos](05-formatos.md) para ver la lista completa.

### DocFormat::matches_path

`matches_path(path)` devuelve `true` cuando se cumple alguna de estas
condiciones:

1. El nombre de archivo en minúsculas coincide con un nombre especial del
   formato.
2. La última extensión en minúsculas está incluida en `extensions()`.

Ejemplos de nombres especiales:

| Formato | Nombres especiales |
| --- | --- |
| `OpenApi` | `openapi.json`, `openapi.yaml`, `openapi.yml`, `swagger.json`, `swagger.yaml`, `swagger.yml` |
| `AsyncApi` | `asyncapi.json`, `asyncapi.yaml`, `asyncapi.yml` |
| `JsonSchema` | cualquier nombre terminado en `.schema.json`, `.schema.yaml` o `.schema.yml` |
| `Toml` | `Cargo.lock` |
| `Ini` | `.editorconfig`, `.gitconfig`, `.npmrc` |
| `Env` | `.env` o cualquier nombre que empiece con `.env.` |
| `Dockerfile` | `Dockerfile`, `Containerfile`, o nombres terminados en `.dockerfile` o `.containerfile` |

Las rutas o extensiones que no son UTF-8 válidas no coinciden.

## parse_format

Convierte un nombre de formato en `DocFormat`. La entrada se pasa a minúsculas
con reglas ASCII y se compara exactamente; no se eliminan espacios al inicio ni
al final. Devuelve `None` para nombres desconocidos.

| Formato | Nombres y alias aceptados |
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

Algunas extensiones reconocidas por `detect_format` no son alias de
`parse_format` a propósito, por ejemplo `geojson`, `ipynb`, `rest`, `ddl`,
`dml`, `sty`, `cls` y `log`.

## detect_format

```rust
pub fn detect_format(path: &Path) -> Option<DocFormat>
```

Prueba cada formato en el orden de `DocFormat::ALL` y devuelve el primero cuyo
`matches_path` da `true`. Las comparaciones de nombre y extensión no distinguen
mayúsculas ASCII. Devuelve `None` si nada coincide o si el nombre o la
extensión no son UTF-8 válidos.

Como los nombres especiales se revisan antes que las extensiones y
`DocFormat::ALL` ubica primero a los formatos de especificación estructurada,
estas rutas se resuelven así:

| Ruta | Formato detectado |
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

Elimina un único BOM U+FEFF al inicio de `text`, delega en el validador del
formato y devuelve los errores. Un vector vacío significa válido. La función no
hace entrada/salida ni modifica estado externo.

### Convenciones de error

| Formatos | Estilo |
| --- | --- |
| JSON, JSONC, JSON5, TOML, YAML, HCL, KDL, GraphQL, SQL, CSS, XML, BibTeX, RON | Primer error con prefijo del formato, por ejemplo `JSON: line 2: ...` |
| Protocol Buffers | Primer error con prefijo `protobuf: ` (en minúsculas) |
| JSONL | Un error por línea inválida: `line N: JSON: ...` |
| SVG | Fallo de escaneo XML como `SVG: line N: ...`; errores estructurales como `line N: ...` |
| OpenAPI, AsyncAPI | Fallo de parseo como un error con prefijo; comprobaciones estructurales como varios errores `OpenAPI: ...` o `AsyncAPI: ...` con rutas lógicas |
| JSON Schema | Fallo de parseo como `JSON Schema: ...`; errores estructurales como `JSON Schema: path: ...` |
| Markdown, RST, AsciiDoc, Org, TeX, Typst, Text, INI, Properties, Env, CSV, TSV, HTML, Dockerfile, Diff, SRT, VTT, ICS | Varios errores, en su mayoría `line N: ...`; algunos agregan mensajes sueltos como `missing level-1 heading (use '# Title')`, `missing WEBVTT header` o `Dockerfile has no FROM instruction` |

Los mensajes exactos son texto legible en inglés. El orden de los errores
suele seguir el orden del código fuente, pero las comprobaciones que iteran
mapas hash (por ejemplo definiciones Markdown sin usar o algunos mapas de
parámetros) pueden emitir errores en orden arbitrario.

## Diagnósticos

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub line: Option<usize>,
    pub message: String,
}

pub fn validate_diagnostics(format: DocFormat, text: &str) -> Vec<Diagnostic>;
```

`validate_diagnostics` ejecuta la misma validación que `validate` y devuelve un
`Diagnostic` por mensaje. `message` es el texto de error original; `line` es el
primer número de línea positivo (base 1) encontrado en el mensaje (patrones
`line N:`, incluidos parsers con prefijo como `JSON: line N: ...`), o `None`
cuando el mensaje no tiene información de línea. `validate` sigue sin cambios y
devuelve `Vec<String>`. La función es pura y no realiza IO.

## formats::links

El módulo de enlaces es público y expone extracción y clasificación puras:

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

`Link` deriva `Debug`, `Clone`, `PartialEq` y `Eq`.

### extract

`extract(format, text)` elimina un BOM inicial y devuelve los enlaces en orden
de aparición:

- Markdown: enlaces inline (`[label](target)`, incluidos destinos `<...>` y
  títulos opcionales) y definiciones de referencia (`[label]: target`). Se
  ignoran front matter, bloques de código con fence y code spans inline.
- HTML: atributos `href` y `src`, omitiendo comentarios, declaraciones y el
  contenido raw de `script`/`style`.
- CSS: `url(...)` y `@import` (con o sin comillas), omitiendo comentarios,
  contenidos de cadenas y referencias de solo fragmento `url(#...)`.
- SVG y XML: atributos `href`, `src` y cualquier `*:href` con namespace.
- reStructuredText: hipervínculos embebidos, directivas
  image/figure/include/literalinclude, destinos independientes, referencias
  internas (`target_`, `` `target`_ ``, `:ref:`) y roles Sphinx
  `:doc:`/`:download:`.
- AsciiDoc: macros `link:`, `xref:`, `<<target>>`, `image::`, `image:` e
  `include::`.
- Org: enlaces `[[target]]` a archivos, URLs, custom IDs y titulares.
- TeX: `\href`, `\url`, `\nolinkurl`, `\includegraphics`, `\input`,
  `\include`, `\lstinputlisting`, `\verbatiminput`, `\hyperref`,
  `\hyperlink` y referencias a etiquetas (`\ref`, `\eqref`, `\pageref`,
  `\autoref`, `\vref`, `\cref`, `\Cref`, `\nameref`).
- Typst: `#link`, `#image`, `#include`, `#import` (se omiten imports de
  paquetes que empiezan con `@`), `#read`, `#bibliography`, `#ref(<label>)` y
  `@label`.
- BibTeX: campos `url` y `file`, y `\url{...}` dentro de valores de campos.
- Protocol Buffers: rutas de `import`, `import public` e `import weak`.
- OpenAPI, AsyncAPI, JSON Schema, JSON, JSONC, JSON5, JSON Lines y YAML:
  destinos `$ref` sin fragmento; las referencias `#...` del mismo archivo se
  omiten.
- iCalendar: propiedades `URL`, `SOURCE`, `ATTACH`, `IMAGE` y `CONFERENCE`.
- Los demás formatos devuelven un vector vacío.

No realiza IO ni acceso a red; quien llama decide cómo resolver las rutas.

### anchors

`anchors(format, text)` devuelve anclas del mismo archivo:

- Markdown: slugs de encabezado de `heading_slugs`.
- HTML: atributos `id` y atributos `name` en `<a>`.
- SVG y XML: atributos `id`.
- reStructuredText: destinos explícitos `.. _label:` y slugs de encabezado.
- AsciiDoc: `[[id]]`, `[#id]`, `anchor:id[]` e IDs de encabezado.
- Org: `#+NAME:`, `:CUSTOM_ID:`, `:ID:`, `<<target>>` y titulares.
- TeX: `\label` y `\hypertarget`.
- Typst: definiciones `<label>`.
- Los demás formatos devuelven un conjunto vacío.

### supports_anchors

`supports_anchors(format)` devuelve `true` para Markdown, HTML, SVG, XML,
reStructuredText, AsciiDoc, Org, TeX y Typst, y `false` para formatos cuyo
resultado de `anchors` siempre es vacío. Quien valida anclas entre archivos la
usa para distinguir un formato sin soporte de un documento destino que
simplemente no tiene anclas.

### is_external y split_anchor

`is_external(target)` compara sin distinguir mayúsculas ASCII contra `http://`,
`https://`, `mailto:`, `tel:`, `ftp:`, `//`, `data:`, `javascript:` y `blob:`.

`split_anchor(target)` separa en el primer `#` y elimina cualquier `?query` de
la ruta y el ancla resultantes, devolviendo `(path, Option<anchor>)`. Un destino
sin `#` devuelve `(path_sin_query, None)`.

## formats::md

El módulo Markdown es público:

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

`Heading` deriva `Debug`, `Clone`, `PartialEq` y `Eq`.
`formats::md::validate` es la misma función que llama
`validate(DocFormat::Markdown, text)`.

### slugify

`slugify(title)` construye la base de un ancla estilo GitHub:

- Las letras ASCII se pasan a minúsculas y los dígitos ASCII se conservan.
- Espacios, `-` y `_` se convierten en un solo `-`, pero solo después de al
  menos un carácter alfanumérico y nunca dos guiones seguidos.
- Todos los demás caracteres, incluida la puntuación y las letras no ASCII, se
  descartan.
- Los guiones iniciales y finales se eliminan.

Ejemplos: `Hello, World!` queda como `hello-world`; `snake_case` queda como
`snake-case`; un título formado solo por puntuación queda como cadena vacía.

### headings

`headings(text)` recorre líneas y devuelve un `Vec<Heading>` ordenado:

- Se omiten las líneas dentro de bloques cercados con comillas invertidas o
  tildes (tres o más caracteres de cerca) y el front matter YAML delimitado por
  `---` o `...`.
- Solo se reconocen encabezados ATX con entre uno y seis `#`; los encabezados
  indentados se aceptan porque se recorta el espacio inicial.
- Los títulos vacíos se omiten.
- Cada encabezado trae su `level`, `title` recortado y `slug` único. El ancla
  base sale de `slugify(title)`. Las anclas repetidas reciben los sufijos `-1`,
  `-2`, etcétera en orden de aparición.
- A diferencia del validador, los encabezados duplicados no se reportan como
  errores; se desambiguan con sufijos.

### heading_slugs

`heading_slugs(text)` devuelve los slugs producidos por `headings(text)` como
un `HashSet<String>` sin orden, por lo que el orden de iteración no está
definido.

## Validación de instancias JSON Schema

```rust
pub fn validate_instance(schema: &str, instance: &str) -> Result<Vec<String>, InstanceError>;
```

`schema` puede ser JSON o YAML (se parsea con el cargador estructurado
compartido); `instance` debe ser JSON estricto. A ambas entradas se les quita un
BOM inicial. La función devuelve `Ok(errors)` con un vector vacío cuando la
instancia coincide, o `Err(InstanceError::Schema(message))` /
`Err(InstanceError::Instance(message))` cuando alguno de los textos falla al
parsearse. `InstanceError` implementa `Display` y `std::error::Error`.

Palabras clave validadas:

- `type` (un nombre o un arreglo; `object`, `array`, `string`, `number`,
  `integer`, `boolean`, `null`; los nombres desconocidos coinciden con
  cualquier valor);
- `required`, `properties` y `additionalProperties: false` para objetos;
- `items` (un único esquema) para arreglos;
- `enum` y `const` para cualquier valor;
- `minLength` y `maxLength` medidos en caracteres para cadenas;
- `minimum` y `maximum` para números;
- esquemas booleanos: `true` acepta cualquier valor y `false` rechaza todos.

Los errores usan rutas `$`, `$.key` y `$[index]`. Esta función no evalúa
destinos `$ref`, `pattern`/`format`, palabras de composición ni la selección de
dialecto de JSON Schema.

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

`Version` y `Report` derivan `Debug`, `Clone`, `PartialEq` y `Eq`.
`Report::is_valid()` devuelve `true` cuando `errors` está vacío.

`changelog::validate(text)` valida un documento Keep a Changelog sin realizar
IO:

- Exige un título de nivel 1 `# `;
- Parsea los encabezados `## ` de versión como `[version]` o el primer token;
  una versión entre corchetes puede llevar una fecha entre paréntesis;
- `Unreleased` (sin distinguir mayúsculas) no necesita fecha; las demás
  versiones necesitan una fecha `YYYY-MM-DD` con mes 1–12, día 1–31 y año >=
  1970;
- Acepta las secciones `### ` `Added`, `Changed`, `Deprecated`, `Removed`,
  `Fixed` y `Security` (sin distinguir mayúsculas, con texto opcional tras
  ` - `);
- Ignora bloques de código con fence.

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

`Report` deriva `Debug`, `Clone`, `PartialEq` y `Eq`.
`Report::is_valid()` devuelve `true` cuando `errors` está vacío.

`editorconfig::validate(text)` quita un BOM inicial y valida un documento
`.editorconfig` sin IO:

- exige `root = true` antes de la primera sección; rechaza otras claves de
  nivel superior;
- las cabeceras de sección son `[nombre]` con nombre no vacío;
- las propiedades deben usar `clave = valor` dentro de una sección;
- comprueba valores conocidos de `indent_style`, `end_of_line`, `charset`,
  `trim_trailing_whitespace`, `insert_final_newline`, `indent_size`,
  `max_line_length` y `tab_width`.

Los comentarios empiezan con `#` o `;`. Los errores llevan prefijo `line N:`
cuando corresponde. La función devuelve la cantidad de secciones y la lista de
errores en un `Report`.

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

`counts::count` clasifica cada línea de `text` como código, comentario o vacía
sin realizar IO. Quien llama entrega los tokens de comentario mediante
`CommentSyntax`: comentarios de línea (`//`, `#`, `--`, ...), un par de bloque
opcional (`/* */`, `<!-- -->`, ...) y si los bloques se anidan. Los literales de
cadena con comilla simple, doble y backtick se omiten para que los marcadores de
comentario dentro de ellos se ignoren.

Una línea es `comments` cuando contiene solo espacios y texto de comentario,
incluidas las líneas vacías dentro de un bloque de comentario. Una línea con
código antes o después de un marcador de comentario es `code`. Una línea con
solo espacios fuera de comentarios es `blank`. `Counts::total()` devuelve
`code + comments + blank`.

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

`extract(source)` devuelve los imports en orden de aparición con `line` base 1.
Reconoce declaraciones `import`, reexportaciones `export ... from`, llamadas
`require()` e `import()` dinámico; ignora comentarios, contenido de strings y
regex, accesos miembro (`obj.import`, `obj.require`) y template literals con
`${...}`. `ImportKind::as_str` devuelve `import`, `export`, `require` o
`dynamic`.

`is_supported(path)` reconoce `.js`, `.jsx`, `.mjs`, `.cjs`, `.ts`, `.tsx`,
`.mts` y `.cts` (sin distinguir mayúsculas). `is_relative` acepta `.`, `..`,
`./...` y `../...`; `is_external` es verdadero para todo especificador que no
sea relativo ni absoluto. Los especificadores absolutos incluyen `/...`,
`\...` y rutas con prefijo de unidad de Windows (`C:/...`, `C:\...`) de forma
consistente en todas las plataformas.

`resolve` devuelve `None` para especificadores externos. Para relativos o
absolutos elimina `?query` y `#fragment`, resuelve contra el directorio padre de
`from_file` y prueba candidatos con `exists`: la ruta exacta, extensiones de
`SOURCE_EXTENSIONS` (`.ts`, `.tsx`, `.mts`, `.cts`, `.d.ts`, `.js`, `.jsx`,
`.mjs`, `.cjs`, `.json`) cuando el destino no tiene extensión ni termina en un
separador de directorio (`/` en todas las plataformas y también `\` en
Windows), reemplazos TypeScript para `.js`/`.jsx`/`.mjs`/`.cjs` y fallbacks
`index.*`. No realiza acceso al sistema de archivos.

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

`check` elimina un BOM UTF-8 inicial (reportado en la línea 1) y divide líneas
por LF. Un CR final se reporta como `crlf` por línea salvo que `allow_crlf` sea
verdadero; los espacios o tabulaciones finales se reportan por línea; las
líneas más largas que `max_line_length` caracteres se reportan como `long-line`;
un texto no vacío sin LF final se reporta una vez como `missing-final-newline`
en su última línea. Los mensajes `message` están en inglés e incluyen el
prefijo `line N:`. `IssueKind::as_str` devuelve `bom`, `crlf`,
`trailing-whitespace`, `missing-final-newline` o `long-line`.
`DEFAULT_MAX_LINE_LENGTH` es `120`.

`check_file` guarda la `path` entregada por quien llama tal cual en un
`FileReport`. `check_files` consume perezosamente pares `(ruta, texto)` en orden
de entrada, guarda la misma ruta y agrega todos los informes en
`Summary.results` (incluidos archivos válidos); `Summary::invalid()` filtra
documentos con problemas, mientras `files`, `invalid_files()` e `issue_count()`
aportan los contadores. La ruta nunca se abre ni se resuelve y estos helpers no
realizan IO.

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

`entries` lista asignaciones `KEY=VALUE` válidas en orden de fuente (línea base
1), maneja un BOM inicial y el prefijo opcional `export ` y omite comentarios,
líneas vacías, líneas mal formadas, nombres de variable inválidos y líneas
dentro de valores entrecomillados multilínea. `keys` devuelve las claves únicas
en orden de primera aparición. Ninguno de los dos helpers devuelve valores.

## Alcance y garantías de validación

- Por diseño, `validate` nunca entra en pánico con cualquier `&str` de
  entrada; tratá cualquier pánico como un bug y reportalo con un reproductor
  mínimo.
- Los validadores son deterministas para la misma entrada, salvo por el orden
  de errores proveniente de la iteración de mapas hash en las pocas
  comprobaciones señaladas arriba.
- Pasar un documento a `validate` no certifica que cumpla con la especificación
  completa del lenguaje. Consultá la
  [referencia de formatos](05-formatos.md) para ver la cobertura y los límites
  de cada validador.
- `count` sigue las mismas convenciones puras y sin pánicos, y no realiza IO.
- `validate_instance`, `validate_diagnostics`, `changelog::validate`,
  `editorconfig::validate`, `counts::count`, los helpers de `hygiene`, los
  helpers de `formats::env` y los helpers de `imports` siguen las mismas
  convenciones puras y sin pánicos, y no realizan IO.
