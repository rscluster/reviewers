# Referencia de la API

La raíz del crate exporta el módulo `formats` y reexporta los elementos más
usados:

```rust
pub mod formats;
pub use formats::{DocFormat, detect_format, parse_format, validate};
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
| `formats::links::Link` | struct | Enlace extraído con `line` y `target` |
| `formats::links::extract` | `fn(DocFormat, &str) -> Vec<Link>` | Extrae enlaces de formatos soportados |
| `formats::links::anchors` | `fn(DocFormat, &str) -> HashSet<String>` | Recolecta anclas del mismo archivo |
| `formats::links::is_external` | `fn(&str) -> bool` | Detecta esquemas de URL externos |
| `formats::links::split_anchor` | `fn(&str) -> (String, Option<String>)` | Separa ruta y ancla |
| `formats::md::validate` | `fn(&str) -> Vec<String>` | Validación de Markdown |
| `formats::md::slugify` | `fn(&str) -> String` | Construye un slug de encabezado |
| `formats::md::heading_slugs` | `fn(&str) -> HashSet<String>` | Anclas únicas de encabezados |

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
    pub fn validate(text: &str) -> Vec<String>;
    pub fn slugify(title: &str) -> String;
    pub fn heading_slugs(text: &str) -> std::collections::HashSet<String>;
}
```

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

### heading_slugs

`heading_slugs(text)` recorre líneas para recolectar anclas únicas de
encabezados Markdown:

- Se omiten las líneas dentro de bloques cercados por tres comillas invertidas.
  Este helper solo reconoce comillas invertidas; no rastrea cercas con tilde.
- Solo se reconocen encabezados ATX con entre uno y seis `#`; los encabezados
  indentados se aceptan porque se recorta el espacio inicial.
- Los títulos vacíos se omiten.
- El ancla base sale de `slugify(title)`. Las anclas repetidas reciben los
  sufijos `-1`, `-2`, etcétera en orden de aparición.
- Devuelve un `HashSet<String>` sin orden. A diferencia del validador, los
  encabezados duplicados no se reportan como errores; se desambiguan con
  sufijos.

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
