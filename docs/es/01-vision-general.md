# Visión general

`reviewers` es una librería de Rust para comprobar la salud de documentos y
formatos de texto. Nace de la necesidad de detectar defectos internos en
documentación y archivos de configuración sin depender de cadenas de
herramientas pesadas ni programas externos.

El crate es una librería `std` pura:

- No tiene dependencias externas.
- No realiza acceso a archivos, procesos ni red.
- Prohíbe el código inseguro con `#![forbid(unsafe_code)]`.
- No guarda estado: quien la usa entrega texto (y un formato al validar) y
  recibe mensajes de error o resultados estructurados.

## Qué valida

El crate incluye 38 validadores de formato agrupados así:

| Grupo | Formatos |
| --- | --- |
| Contratos de API y esquemas | OpenAPI, AsyncAPI, JSON Schema |
| Familia JSON | JSON, JSONC, JSON5, JSON Lines |
| Configuración y datos | TOML, YAML, INI, Java properties, dotenv, CSV, TSV, HCL, KDL, RON |
| Marcado y web | XML, SVG, HTML, CSS |
| Documentos | Markdown, reStructuredText, AsciiDoc, Org, TeX, Typst, texto plano |
| Build, multimedia y localización | gettext PO, BibTeX, Dockerfile, unified diff, SRT, WebVTT, iCalendar |
| Lenguajes de consulta y esquemas | GraphQL, SQL, Protocol Buffers |

Cada validador se centra en problemas estructurales, léxicos o de referencias
cruzadas que resultan útiles al escribir y revisar: claves y campos duplicados,
delimitadores sin balancear, secciones obligatorias ausentes, referencias
locales sin resolver, bloques de parche mal formados, tiempos de subtítulos
inválidos y defectos similares a nivel de documento.

## Clasificación de líneas

`counts::count(text, syntax)` es un helper puro de texto que clasifica cada
línea como código, comentario o vacía. Quien llama entrega los tokens de
comentario mediante `CommentSyntax` (comentarios de línea, par de bloque
opcional y anidamiento); el crate no incluye una lista de lenguajes ni realiza
IO. Los literales de cadena delimitados por `'`, `"` o backtick se omiten para
que los marcadores de comentario dentro de cadenas se ignoren.

## Higiene de archivos y claves de entorno

Además de los validadores de formato, el crate expone dos helpers puros con
el mismo modelo sin IO:

- `hygiene` reporta un BOM UTF-8 inicial, finales de línea CRLF, espacios o
  tabulaciones finales, falta de salto de línea final y líneas más largas que
  un límite opcional de caracteres como valores `Issue` (`line`, `kind`,
  `message`). Usá `check` para texto crudo, `check_file` para un documento
  nombrado (`FileReport`) o `check_files` para un lote de pares `(ruta, texto)`
  (`Summary` con contadores, `results` por archivo e iteración de archivos con
  problemas). `DEFAULT_MAX_LINE_LENGTH` es 120.
- `formats::env::entries(text)` y `formats::env::keys(text)` extraen
  asignaciones dotenv y claves únicas en orden de primera aparición sin
  exponer valores, omitiendo comentarios, líneas inválidas y valores
  entrecomillados multilínea.

## Principios de diseño

- **Funciones puras sobre texto.** No se lee nada del disco; el acceso a
  archivos es responsabilidad de quien llama. Esto permite usar el crate en
  editores, servicios web, scripts de build y pruebas.
- **Cero dependencias.** La librería compila solo con la biblioteca estándar de
  Rust.
- **Comprobaciones rápidas y livianas.** Los validadores implementan parsers o
  escáneres enfocados en lugar de frontales completos de lenguaje.
- **Diagnósticos legibles.** Cada error es un `String` plano con número de
  línea o una ruta lógica cuando está disponible.
- **Metadatos de detección estables.** Los formatos exponen nombre canónico,
  extensiones, coincidencia por ruta y alias de nombre.

## Qué no hace

`reviewers` es un linter, no un compilador, renderizador ni validador completo
de gramáticas.

- No renderiza, compila ni ejecuta documentos.
- No resuelve referencias externas, importaciones, inclusiones ni archivos
  enlazados. Los punteros locales `$ref` en OpenAPI, AsyncAPI y JSON Schema se
  comprueban dentro del mismo documento; las referencias externas se ignoran.
- No implementa todos los rincones de los estándares referenciados. Cada
  formato usa un subconjunto pragmático que se documenta en la
  [referencia de formatos](05-formatos.md).
- No ofrece correcciones automáticas ni rangos estructurados. Los errores son
  cadenas, y algunos formatos reportan solo el primer error de parseo mientras
  otros acumulan varios errores estructurales.
- No sanea la entrada ni vuelve seguro contenido no confiable para renderizar.
  Usa un parser o sanitizador dedicado al cargar documentos no confiables.
- Los mensajes de error están escritos en inglés.

## Puntos de entrada

| Elemento | Propósito |
| --- | --- |
| `DocFormat` | Enum con todos los formatos soportados y sus metadatos de detección |
| `parse_format` | Convierte un nombre o alias de formato en `DocFormat` |
| `detect_format` | Infiere un formato a partir de una ruta de archivo |
| `validate` | Valida el texto de un documento para un formato elegido |
| `validate_diagnostics` | Devuelve entradas `Diagnostic` con números de línea parseados |
| `validate_instance` | Valida un documento JSON contra un subconjunto de JSON Schema |
| `InstanceError` | Indica si falló el parseo del esquema o de la instancia |
| `counts::count` | Clasifica líneas como código, comentario o vacías |
| `Counts` | Conteos de líneas de código, comentario y vacías |
| `CommentSyntax` | Tokens de comentario de línea y bloque para `count` |
| `formats::links::extract` | Extrae enlaces de los formatos documentales soportados |
| `formats::links::anchors` | Recolecta anclas del mismo archivo para un formato soportado |
| `formats::links::supports_anchors` | Indica si un formato define anclas |
| `formats::links::is_external` | Clasifica esquemas de URL externos |
| `formats::links::split_anchor` | Separa un destino en ruta y ancla opcional |
| `imports::extract` / `resolve` | Extrae imports JS/TS y resuelve rutas relativas |
| `Import` / `ImportKind` | Ubicación, especificador y tipo de import |
| `formats::md::Heading` | Nivel, título y slug único de un encabezado |
| `formats::md::headings` | Construye un índice ordenado de encabezados Markdown |
| `formats::md::slugify` | Genera un slug amigable para URL a partir de un título |
| `formats::md::heading_slugs` | Recolecta anclas únicas de encabezados Markdown |
| `formats::md::toc` / `render_toc` | Renderiza un índice Markdown |
| `changelog::validate` / `notes` | Valida un changelog o extrae una sección de versión |
| `editorconfig::validate` / `matches` | Valida `.editorconfig` y compara globs |
| `semver::parse` / `is_valid` / `Version` | Parsea y compara versiones SemVer 2.0.0 |
| `hygiene::check` / `check_file` / `check_files` | Revisa texto, un documento nombrado o un lote de archivos |
| `hygiene::FileReport` / `Summary` | Problemas por documento y contadores agregados de archivos |
| `formats::env::entries` / `keys` | Extrae asignaciones y claves únicas de dotenv sin valores |

## Modelo de errores

`validate` siempre devuelve `Vec<String>`. Un vector vacío significa que no se
encontraron problemas. Un vector no vacío contiene uno o más mensajes. Según el
formato, los mensajes siguen uno de estos estilos:

- `PREFIX: line N: message` para parsers que abortan en el primer error, como
  JSON, TOML, YAML, HCL, KDL, GraphQL, SQL, Protocol Buffers, CSS, XML,
  BibTeX y RON.
- `line N: message` para escáneres que acumulan errores, como Markdown,
  reStructuredText, AsciiDoc, Org, TeX, Typst, texto plano, INI, properties,
  dotenv, CSV, TSV, HTML, errores estructurales de SVG, Dockerfile, unified
  diff, SRT, WebVTT e iCalendar.
- `OpenAPI: ...`, `AsyncAPI: ...` o `JSON Schema: path: ...` para las
  comprobaciones de especificaciones estructuradas, incluyendo rutas lógicas
  como `#/paths/...`.

Consultá la [referencia de la API](04-api.md) para ver las convenciones
completas.

## Estructura del proyecto

```text
reviewers/
├── Cargo.toml
├── LICENSE
├── README.md
├── examples/
│   ├── markdown_slugs.rs
│   └── validate_file.rs
├── src/
│   ├── lib.rs
│   ├── changelog.rs
│   ├── editorconfig.rs
│   ├── hygiene.rs
│   ├── imports.rs
│   ├── semver.rs
│   ├── platform/
│   │   ├── mod.rs
│   │   ├── unix/mod.rs
│   │   └── windows/mod.rs
│   └── formats/
│       ├── mod.rs
│       ├── links.rs
│       ├── util.rs
│       ├── md/
│       │   ├── mod.rs
│       │   └── slug.rs
│       ├── jsonschema/
│       │   ├── mod.rs
│       │   └── instance.rs
│       └── <format>/mod.rs
└── docs/
    ├── README.md
    ├── en/
    └── es/
```

`src/formats/mod.rs` contiene `DocFormat`, la coincidencia por ruta,
`parse_format`, `detect_format` y el despacho de `validate`. Cada formato vive
en su propio módulo bajo `src/formats/`. Los módulos `links`, `md` y `env` son
públicos para que se puedan usar directamente sus helpers; la validación de
instancias JSON Schema se reexporta en la raíz del crate; `changelog`,
`editorconfig`, `hygiene`, `imports` y `semver` son módulos públicos de nivel
superior. `src/platform/<os>/` contiene las reglas de separadores de directorio
del host usadas por `imports::resolve` (`unix/` para Linux, macOS y otros Unix,
`windows/` para Windows); validadores y helpers de texto siguen siendo
independientes del SO.

## Mapa de documentación

- [Instalación](02-instalacion.md): requisitos y cómo agregar la dependencia.
- [Uso](03-uso.md): flujos de trabajo y ejemplos prácticos.
- [Referencia de la API](04-api.md): tipos, funciones y convenciones de error.
- [Referencia de formatos](05-formatos.md): detección y reglas de validación
  por formato.
- [Desarrollo](06-desarrollo.md): comprobaciones locales, estructura del
  repositorio y publicaciones.
