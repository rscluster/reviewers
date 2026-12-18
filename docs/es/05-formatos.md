# Referencia de formatos

Esta página documenta todos los formatos soportados por `reviewers`: cómo se
detectan, qué comprueba su validador, qué no comprueba y cómo reporta errores.

Todos los formatos comparten estos comportamientos:

- `validate` elimina un único BOM U+FEFF al inicio antes de despachar.
- La detección por ruta compara el nombre de archivo y la extensión final en
  minúsculas con reglas ASCII.
- Los nombres especiales tienen precedencia sobre la coincidencia ordinaria por
  extensión.
- Los mensajes de error son texto en inglés. Algunos validadores se detienen en
  el primer error de parseo; otros acumulan varios errores estructurales.
  Consultá la [referencia de la API](04-api.md) para las convenciones globales.

## Metadatos de detección

| Formato | `as_str()` | Extensiones | Alias de `parse_format` | Nombres especiales |
| --- | --- | --- | --- | --- |
| OpenAPI | `openapi` | `openapi` | `openapi`, `swagger` | `openapi.json`, `openapi.yaml`, `openapi.yml`, `swagger.json`, `swagger.yaml`, `swagger.yml` |
| AsyncAPI | `asyncapi` | `asyncapi` | `asyncapi` | `asyncapi.json`, `asyncapi.yaml`, `asyncapi.yml` |
| JSON Schema | `jsonschema` | `jsonschema`, `schema` | `jsonschema`, `json-schema`, `schema` | sufijos `.schema.json`, `.schema.yaml`, `.schema.yml` |
| JSON | `json` | `json`, `geojson`, `webmanifest`, `ipynb`, `har`, `avsc` | `json` | ninguno |
| JSONC | `jsonc` | `jsonc` | `jsonc` | ninguno |
| JSON5 | `json5` | `json5` | `json5` | ninguno |
| JSON Lines | `jsonl` | `jsonl`, `ndjson` | `jsonl`, `ndjson` | ninguno |
| TOML | `toml` | `toml` | `toml` | `Cargo.lock` |
| YAML | `yaml` | `yaml`, `yml` | `yaml`, `yml` | ninguno |
| Markdown | `md` | `md`, `markdown`, `mdown`, `mkd`, `mdx` | `markdown`, `md`, `mdown`, `mkd`, `mdx` | ninguno |
| SVG | `svg` | `svg` | `svg` | ninguno |
| XML | `xml` | `xml`, `xhtml`, `xsl`, `xslt`, `rss`, `atom`, `plist`, `csproj`, `vbproj`, `fsproj`, `props`, `targets`, `xaml`, `xsd`, `wsdl`, `resx`, `gpx`, `kml`, `xul`, `xht` | `xml` | ninguno |
| INI | `ini` | `ini`, `cfg`, `conf`, `editorconfig`, `desktop` | `ini`, `editorconfig` | `.editorconfig`, `.gitconfig`, `.npmrc` |
| Java properties | `properties` | `properties` | `properties` | ninguno |
| dotenv | `env` | `env` | `env`, `dotenv` | `.env`, cualquier nombre que empiece con `.env.` |
| CSV | `csv` | `csv` | `csv` | ninguno |
| TSV | `tsv` | `tsv`, `tab` | `tsv`, `tab` | ninguno |
| HCL | `hcl` | `hcl`, `tf`, `tfvars`, `nomad` | `hcl`, `terraform`, `tf` | ninguno |
| KDL | `kdl` | `kdl` | `kdl` | ninguno |
| GraphQL | `graphql` | `graphql`, `gql` | `graphql`, `gql` | ninguno |
| SQL | `sql` | `sql`, `ddl`, `dml` | `sql` | ninguno |
| Protocol Buffers | `proto` | `proto` | `proto`, `protobuf` | ninguno |
| HTML | `html` | `html`, `htm`, `shtml` | `html`, `htm` | ninguno |
| reStructuredText | `rst` | `rst`, `rest` | `rst`, `restructuredtext` | ninguno |
| AsciiDoc | `adoc` | `adoc`, `asciidoc` | `adoc`, `asciidoc` | ninguno |
| Org | `org` | `org` | `org` | ninguno |
| TeX | `tex` | `tex`, `latex`, `sty`, `cls` | `tex`, `latex` | ninguno |
| Typst | `typ` | `typ` | `typ`, `typst` | ninguno |
| Texto plano | `text` | `txt`, `text`, `log` | `text`, `txt`, `plain` | ninguno |
| gettext PO | `po` | `po`, `pot` | `po`, `pot`, `gettext` | ninguno |
| BibTeX | `bib` | `bib`, `bibtex` | `bib`, `bibtex` | ninguno |
| Unified diff | `diff` | `diff`, `patch` | `diff`, `patch` | ninguno |
| SRT | `srt` | `srt` | `srt` | ninguno |
| WebVTT | `vtt` | `vtt` | `vtt`, `webvtt` | ninguno |
| iCalendar | `ics` | `ics`, `ical`, `ifb` | `ics`, `ical`, `icalendar` | ninguno |
| CSS | `css` | `css`, `scss`, `less` | `css`, `scss`, `less` | ninguno |
| Dockerfile | `dockerfile` | `dockerfile`, `containerfile` | `dockerfile`, `containerfile` | `Dockerfile`, `Containerfile`, sufijos `.dockerfile`, `.containerfile` |
| RON | `ron` | `ron` | `ron` | ninguno |

## Contratos de API y esquemas

### OpenAPI

**Estilo de errores:** un fallo de parseo devuelve un error `OpenAPI: ...`; las
comprobaciones estructurales acumulan varios errores `OpenAPI: ...` con rutas
como `#/paths/...`.

**Comprobaciones:**

- Acepta JSON o el subconjunto YAML incorporado. La raíz debe ser un objeto.
- Rechaza campos de nivel superior desconocidos excepto extensiones `x-`. Los
  campos permitidos son `openapi`, `info`, `jsonSchemaDialect`, `servers`,
  `paths`, `webhooks`, `components`, `security`, `tags` y `externalDocs`.
- Exige que `openapi` sea una versión `3.x` en cadena, que `info.title` e
  `info.version` sean cadenas no vacías y que `paths` sea un objeto.
- Valida arreglos de servidores, plantillas de ruta, elementos de ruta,
  operaciones, parámetros, cuerpos de petición, respuestas y tipos de medio.
- Comprueba los marcadores de ruta contra los parámetros de ruta declarados y
  reporta parámetros faltantes, no coincidentes o duplicados. Los parámetros de
  ruta deben definir `required: true`.
- Los códigos de respuesta deben ser `default`, tres dígitos o `1XX` a `5XX`
  (solo `X` mayúscula).
- Valida esquemas de componentes, parámetros y tipos de medio con el validador
  compartido de nodos JSON Schema.
- Comprueba la existencia de cada puntero `$ref` local (`#/...`) usando
  escape de JSON Pointer. Las referencias externas se ignoran.
- Detecta valores `operationId` duplicados entre operaciones de rutas.

**Límites:**

- No distingue la semántica del dialecto de esquema de OpenAPI 3.0 y 3.1.
- No valida esquemas de seguridad, callbacks, definiciones de tags, ejemplos ni
  contenido de `externalDocs`.
- No resuelve ni desreferencia esquemas referenciados.
- No comprueba la unicidad de `operationId` en operaciones de webhooks.

### AsyncAPI

**Estilo de errores:** un fallo de parseo devuelve un error `AsyncAPI: ...`;
las comprobaciones estructurales acumulan varios errores `AsyncAPI: ...` con
rutas como `#/channels/...`.

**Comprobaciones:**

- Acepta JSON o el subconjunto YAML incorporado. La raíz debe ser un objeto.
- Rechaza campos de nivel superior desconocidos excepto extensiones `x-`. Los
  campos permitidos son `asyncapi`, `id`, `info`, `servers`,
  `defaultContentType`, `channels`, `operations`, `components`, `tags` y
  `externalDocs`.
- Exige una versión `asyncapi` `2.x` o `3.x`, `info` con `title` y `version`
  no vacíos, y un objeto `channels`.
- Valida entradas de `servers` (`url`, `protocol`), `defaultContentType`
  (debe ser una cadena de tipo medio con `/` cuando está presente),
  direcciones de canal, parámetros de canal y operación, y referencias
  locales.
- Comprueba los marcadores de plantilla de canal contra los parámetros
  declarados y reporta parámetros faltantes o sin usar.
- Valida mensajes, payloads, headers y esquemas de componentes con el validador
  compartido de nodos JSON Schema.
- Para versión 2, exige que cada canal defina `publish` o `subscribe` y que
  cada operación incluya `message`.
- Para versión 3, valida las `operations` de nivel superior con `action` igual
  a `send` o `receive` y valores `operationId` únicos.
- Comprueba cada puntero `$ref` local e ignora las referencias externas.

**Límites:**

- No valida bindings de canal, variables de servidor, seguridad, tags,
  ejemplos ni traits de mensajes.
- Los canales de versión 3 no requieren `publish` ni `subscribe`.
- Un canal v3 que todavía tenga `publish` o `subscribe` se revisa con las
  reglas de operación de v2.
- No resuelve esquemas ni mensajes referenciados.

### JSON Schema

**Estilo de errores:** un fallo de parseo devuelve un error `JSON Schema: ...`;
las comprobaciones estructurales acumulan errores `JSON Schema: path: ...`,
donde `path` es lógico, por ejemplo `#/properties/id/type`.

**Comprobaciones:**

- Acepta JSON o el subconjunto YAML incorporado mediante el cargador
  estructurado compartido. Los esquemas raíz pueden ser objetos o booleanos.
- Valida palabras clave de esquema:
  - `type` debe ser una cadena de tipo válida o un arreglo no vacío de tipos
    válidos y únicos: `null`, `boolean`, `object`, `array`, `number`, `string`,
    `integer`.
  - `enum` debe ser un arreglo no vacío y sin duplicados.
  - `required` debe ser un arreglo no vacío de cadenas no vacías y únicas.
  - `properties`, `patternProperties`, `$defs`, `definitions` y
    `dependentSchemas` deben ser objetos cuyos valores sean nodos de esquema
    válidos.
  - `items`, `additionalProperties`, `additionalItems`, `contains`,
    `propertyNames`, `not`, `if`, `then`, `else`, `unevaluatedProperties` y
    `unevaluatedItems` deben ser nodos de esquema válidos; un `items` con
    arreglo se trata como tupla y se valida cada elemento.
  - `prefixItems`, `allOf`, `anyOf` y `oneOf` deben ser arreglos de nodos de
    esquema válidos; `allOf`, `anyOf` y `oneOf` deben ser no vacíos.
  - `dependencies` debe ser un objeto; los valores que no son arreglos se
    validan como esquemas.
  - Las palabras de tamaño y conteo (`minLength`, `maxLength`, `minItems`,
    `maxItems`, `minProperties`, `maxProperties`, `minContains`,
    `maxContains`) deben ser enteros no negativos.
  - Los límites numéricos (`minimum`, `maximum`, `exclusiveMinimum`,
    `exclusiveMaximum`, `multipleOf`) deben ser números finitos; `multipleOf`
    debe ser mayor que cero.
  - Se comprueban los rangos `minLength`/`maxLength`, `minItems`/`maxItems` y
    `minProperties`/`maxProperties` para detectar mínimos mayores que máximos.
  - Las palabras booleanas `uniqueItems`, `readOnly`, `writeOnly` y
    `deprecated` deben ser booleanos.
  - Las palabras de cadena como `pattern`, `format`, `$schema`, `$id`, `title`,
    `description`, `$comment`, `contentEncoding` y `contentMediaType` deben ser
    cadenas.
- Comprueba cada puntero `$ref` local e ignora las referencias externas.

**Límites:**

- No selecciona ni aplica un dialecto de JSON Schema a partir de `$schema`.
- No compila expresiones regulares, no verifica valores de `format` y no valida
  valores de `default` ni `examples`.
- No comprueba que las propiedades de `required` existan en `properties`.
- No valida `dependencies` con valor de arreglo ni resuelve esquemas
  referenciados.

**Validación de instancias:** `validate_instance(schema, instance)` valida un
documento JSON estricto contra un subconjunto de JSON Schema en JSON o YAML
(`type`, `required`, `properties`, `additionalProperties: false`, `items`,
`enum`, `const`, `minLength`, `maxLength`, `minimum`, `maximum` y esquemas
booleanos). Reporta errores con rutas `$` y no evalúa `$ref`, `pattern`,
`format`, palabras de composición ni selección de dialecto.

## Familia JSON

### JSON

**Estilo de errores:** primer error con prefijo, por ejemplo
`JSON: line 2: ...` o `JSON: unexpected end of input`.

**Comprobaciones:**

- Parsea un único valor JSON estricto y espacios finales opcionales.
- Soporta objetos, arreglos, cadenas con escapes estándar y `\uXXXX`, números
  con fracción y exponente, y `true`, `false`, `null`.
- Rechaza claves duplicadas en objetos, comas finales, comentarios, cadenas con
  comillas simples, claves sin comillas, caracteres sobrantes tras el valor
  raíz, caracteres de control en cadenas, escapes inválidos y números mal
  formados.

**Límites:**

- Reporta solo el primer error del parser.
- Los espacios usan las reglas Unicode de espacios, no solo los espacios ASCII
  de JSON.
- Los números se parsean como `f64`, por lo que no se conserva precisión
  arbitraria.
- Los pares sustitutos Unicode en escapes `\u` no se combinan y se rechazan.
- El parser es liviano y no es una suite completa de conformidad RFC 8259.

### JSONC

**Estilo de errores:** primer error con prefijo, ya sea
`JSONC: line N: ...` por un comentario de bloque sin cerrar o `JSONC: ...` del
parser JSON estricto.

**Comprobaciones:**

- Elimina comentarios de línea `//` y de bloque `/* ... */` respetando cadenas
  con comillas dobles y escapes.
- Conserva los saltos de línea para que las líneas de error del parser sigan
  alineadas.
- Rechaza comentarios de bloque sin cerrar.
- Parsea el texto restante como JSON estricto.

**Límites:**

- No permite comas finales, comillas simples ni claves sin comillas.
- Reporta solo el primer error.

### JSON5

**Estilo de errores:** primer error con prefijo `JSON5: ...`.

**Comprobaciones:**

- Acepta comentarios `//` y `/* ... */`, cadenas con comillas simples, claves
  identificadoras sin comillas, comas finales, números con `+` inicial,
  números hexadecimales, `Infinity`, `NaN` y formas con signo.
- Rechaza claves duplicadas en objetos.

**Límites:**

- Implementa un subconjunto permisivo de JSON5, no un validador JSON5
  completo.
- Los números hexadecimales se aceptan sintácticamente pero se guardan como
  cero.
- `-Infinity` y `-NaN` con signo no conservan el signo.
- Los escapes desconocidos se aceptan y los escapes `\u` inválidos se omiten en
  silencio.
- Reporta solo el primer error.

### JSON Lines

**Estilo de errores:** acumula un error por cada línea no vacía inválida con
`line N: JSON: ...`.

**Comprobaciones:**

- Valida cada línea no vacía de forma independiente como JSON estricto.
- Permite cualquier valor JSON por línea, no solo objetos.
- Omite líneas en blanco o solo con espacios y acepta la ausencia de salto de
  línea final.

**Límites:**

- No exige que los registros sean objetos.
- Reporta errores del parser con su texto original.
- Cada línea se valida completa; una línea con datos sobrantes se reporta como
  error.

## Configuración y datos

### TOML

**Estilo de errores:** primer error con prefijo `TOML: line N: ...`.

**Comprobaciones:**

- Parsea tablas `[a.b]`, cabeceras de arreglo de tablas `[[a]]`, claves con
  puntos y pares clave/valor con claves entrecomilladas o desnudas.
- Detecta cabeceras de tabla duplicadas y claves duplicadas dentro del mismo
  contexto de tabla.
- Soporta cadenas básicas y literales, cadenas multilínea, escapes, arreglos,
  tablas en línea, booleanos, números y tokens laxos de fecha/hora.
- Maneja comentarios y finales de línea.

**Límites:**

- Reporta solo el primer error.
- No valida fechas reales de calendario ni rangos numéricos.
- Las tablas en línea se restringen a una sola línea.
- No detecta todos los conflictos de redefinición de tablas o claves, entradas
  duplicadas de arreglo de tablas ni errores semánticos de tipos.
- El reconocimiento de números y fechas es léxico y permisivo (por ejemplo,
  puede aceptar guiones bajos en posiciones inusuales y ceros iniciales).

### YAML

**Estilo de errores:** primer error con prefijo `YAML: line N: ...`.

**Comprobaciones:**

- Divide flujos multidocumento en los límites `---` y `...` y valida cada
  documento.
- Rechaza tabulaciones en la indentación.
- Parsea mapeos de bloque, secuencias de bloque, bloques anidados, arreglos y
  mapas de flujo, escalares entrecomillados, escalares de bloque, anclas y
  alias dentro del subconjunto incorporado.
- Rechaza claves duplicadas en mapeos, excepto la clave de mezcla `<<`.
- Comprueba los alias contra anclas definidas antes en el mismo documento.
- Rechaza `: ` sin comillas dentro de valores escalares planos, colecciones de
  flujo inválidas, colecciones de flujo sin cerrar y texto después de escalares
  entrecomillados.

**Límites:**

- Implementa un subconjunto práctico de YAML, no la especificación completa de
  YAML 1.1 o 1.2.
- Las etiquetas se parsean sintácticamente pero no tienen semántica.
- Las claves de mezcla (`<<`) se guardan literalmente y no mezclan claves.
- Los alias se resuelven a nulo a efectos de validación y deben referirse a un
  ancla anterior.
- El contenido de los escalares de bloque se consume sin validación semántica.
- No se implementa el plegado de escalares planos o entrecomillados en varias
  líneas.
- Los booleanos de YAML 1.1 como `yes`, `no`, `on` y `off` siguen siendo
  cadenas.
- `parse_structured` usa solo el primer documento cuando otros validadores
  cargan YAML.

### INI

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Omite líneas vacías y comentarios completos con `;` o `#`.
- Valida cabeceras `[section]`: exige `]` de cierre y nombre no vacío.
- Exige líneas `key = value` o `key: value` salvo que sean líneas de
  continuación indentadas dentro de una sección.
- Rechaza claves vacías y detecta claves duplicadas dentro de la misma sección,
  incluyendo apariciones repetidas del mismo nombre de sección.
- Reporta comillas desbalanceadas en valores.

**Límites:**

- No valida la semántica de `.gitconfig`; la semántica de `.editorconfig`
  está disponible mediante `editorconfig::validate`.
- Las claves y secciones distinguen mayúsculas.
- No elimina comentarios en línea.
- Las líneas de continuación se ignoran en lugar de concatenarse.
- Las cabeceras de sección repetidas se aceptan y comparten espacio de claves.

### Java properties

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Une líneas de continuación terminadas en una cantidad impar de barras
  invertidas y reporta una continuación final sin contenido.
- Omite líneas vacías y comentarios que empiezan con `#` o `!`.
- Rechaza claves vacías y claves duplicadas (distinguiendo mayúsculas).
- Usa el primer `=` o `:` sin escapar como separador.

**Límites:**

- Las líneas sin `=` ni `:` se ignoran en silencio.
- No valida valores, secuencias de escape, escapes Unicode ni reglas de
  espacios más allá del recorte.
- No elimina comentarios en línea.

### dotenv

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Omite líneas vacías y comentarios `#`.
- Acepta un prefijo inicial opcional `export `.
- Exige `KEY=VALUE`.
- Valida nombres de variable: primer carácter `_` o letra ASCII, caracteres
  restantes `_` o alfanuméricos ASCII.
- Detecta nombres de variable duplicados (distinguiendo mayúsculas).
- Rastrea valores entre comillas simples o dobles que ocupan varias líneas y
  reporta comillas sin cerrar.

**Límites:**

- No elimina comentarios en línea ni decodifica escapes.
- No valida interpolación como `${NAME}`.
- Solo reconoce `export ` exactamente en minúsculas.
- Las líneas dentro de un valor entrecomillado multilínea no se validan.

**Helpers públicos:** `formats::env::entries` lista asignaciones válidas con
números de línea y `formats::env::keys` devuelve claves únicas en orden de
primera aparición. Ambos usan las mismas reglas de comentarios, claves y
comillas multilínea que el validador y nunca devuelven valores.

### CSV

**Estilo de errores:** varios errores; las diferencias de ancho se acumulan,
mientras que el primer error fatal de sintaxis de registro detiene el parseo.

**Comprobaciones:**

- Parsea registros con delimitador coma y soporta campos entrecomillados,
  comillas duplicadas (`""`), finales de línea CRLF y campos entrecomillados
  que ocupan varias líneas.
- Usa el primer registro para establecer la cantidad esperada de columnas y
  reporta diferencias de ancho en registros posteriores, incluyendo la línea
  del primer registro.
- Omite líneas en blanco al contar registros.
- Rechaza campos entrecomillados sin cerrar, comillas dentro de campos sin
  comillas y caracteres inesperados después de comillas de cierre.

**Límites:**

- Sin semántica de cabeceras, comprobación de columnas duplicadas ni soporte
  de comentarios.
- Reglas estrictas de comillas: un espacio después de la comilla de cierre es
  un error.
- Un retorno de carro aislado se trata como dato común.
- Reporta el primer error fatal de sintaxis pero sigue acumulando diferencias
  de ancho encontradas antes.

### TSV

**Estilo de errores:** igual que CSV.

**Comprobaciones:**

- Usa la misma máquina de estados que CSV con tabulación como delimitador en
  lugar de coma.
- Las tabulaciones dentro de campos entrecomillados se conservan como
  contenido.

**Límites:** idénticos a CSV, con tabulación como separador de campos.

### HCL

**Estilo de errores:** primer error con prefijo `HCL: line N: ...`.

**Comprobaciones:**

- Escaneo léxico de comentarios de línea `#` y `//` y de bloque `/* ... */`.
- Comprueba cadenas entrecomilladas de una línea con escapes.
- Comprueba heredocs `<<MARKER` y `<<-MARKER` hasta su marcador de cierre.
- Verifica delimitadores `{}`, `[]` y `()` balanceados y del tipo correcto.

**Límites:**

- Solo escáner; no parsea atributos, bloques, expresiones, interpolación ni
  etiquetas.
- Reporta solo el primer error.
- No valida semántica específica de Terraform.
- El reporte de delimitador sin cerrar nombra solo el último delimitador
  abierto.

### KDL

**Estilo de errores:** primer error con prefijo `KDL: line N: ...`.

**Comprobaciones:**

- Escaneo léxico de comentarios de línea `//`, `/-` y de bloque anidados
  `/* ... */`.
- Comprueba cadenas entrecomilladas con escapes, cadenas crudas `#"..."#` con
  la cantidad de `#` correspondiente y anotaciones de tipo al inicio de línea.
- Verifica delimitadores `{}` y `()` balanceados.

**Límites:**

- Solo escáner; no valida nodos, argumentos, propiedades ni valores KDL.
- Reporta solo el primer error.
- La detección de anotaciones de tipo es heurística y solo reconoce
  anotaciones al inicio de una línea.
- Solo rastrea `{}` y `()`.

### RON

**Estilo de errores:** primer error con prefijo `RON: line N: ...`.

**Comprobaciones:**

- Parsea un valor RON de nivel superior con comentarios `//`, comentarios de
  bloque anidados `/* ... */`, cadenas, literales de carácter, tuplas, structs
  con campos, listas, mapas, átomos y atributos `#`.
- Exige comas entre elementos cuando corresponde y permite comas finales.
- Rechaza claves duplicadas en mapas cuando la clave es una cadena o un
  literal de carácter.
- Rechaza cadenas, caracteres o comentarios sin cerrar y caracteres sobrantes
  después del valor superior.

**Límites:**

- Sin validación de esquema, tipos ni nombres de campos.
- No detecta campos duplicados en structs con nombre.
- La sintaxis numérica es permisiva y no valida los átomos como números.
- No soporta identificadores crudos ni la gramática completa de RON.
- Reporta solo el primer error.

## Marcado y web

### XML

**Estilo de errores:** primer error con prefijo `XML: line N: ...`.

**Comprobaciones:**

- Valida estructura de etiquetas: apertura y cierre coincidentes, elementos sin
  cerrar, etiquetas de cierre inesperadas, múltiples raíces y raíz obligatoria.
- Valida sintaxis de atributos: espacio antes del atributo, valores
  entrecomillados, atributos duplicados por etiqueta, valores sin cerrar y `<`
  dentro de valores.
- Valida comentarios (`--` prohibido dentro), secciones CDATA dentro de la
  raíz, instrucciones de procesamiento y ubicación de `DOCTYPE`.
- Valida referencias de entidad: `&...;` terminadas, referencias numéricas con
  dígitos y reglas de caracteres para referencias con nombre.
- Solo permite espacios fuera del elemento raíz.

**Límites:**

- No valida espacios de nombres, DTD, esquemas, semántica de atributos ni IDs.
- Los valores de entidades no se expanden ni se decodifican.
- No valida versión ni codificación de la declaración XML.
- Reporta solo el primer error; solo nombra el elemento sin cerrar más interno.

### SVG

**Estilo de errores:** los fallos del escaneo XML se devuelven como
`SVG: line N: ...`; las comprobaciones estructurales de SVG devuelven varios
errores `line N: ...`.

**Comprobaciones:**

- Reutiliza el escáner de etiquetas XML para verificar buena formación.
- Exige que el nombre del elemento raíz sea exactamente `svg` (distinguiendo
  mayúsculas).
- Detecta valores de atributo `id` duplicados en el documento.
- Resuelve referencias `href` y `*:href` que empiezan con `#` y referencias
  `url(#...)` en valores de atributos contra los IDs recolectados.

**Límites:**

- No exige espacios de nombres, `xmlns`, `viewBox` ni dimensiones.
- No valida nombres de elementos o atributos SVG, estilos ni trazados.
- Las referencias externas se ignoran.
- Se permiten referencias hacia adelante porque primero se recolectan todos
  los IDs.

### HTML

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Controla el balance de etiquetas con una pila que conoce elementos vacíos y
  elementos con etiqueta de cierre opcional.
- Detecta atributos duplicados dentro de una etiqueta.
- Detecta valores `id` no vacíos duplicados.
- Detecta referencias `href="#id"` y `for="id"` sin resolver.
- Rechaza comentarios, declaraciones y etiquetas sin cerrar.
- Omite cuerpos de `script` y `style` hasta su etiqueta de cierre.
- Entiende la sintaxis auto-cerrada.

**Límites:**

- No exige `<!doctype>`, `<html>`, `<head>` ni `<body>`.
- No valida valores de atributos, ARIA, CSS ni JavaScript.
- No impone reglas de anidación ni ubicación de elementos.
- Los nombres de etiquetas y atributos no distinguen mayúsculas.
- Los elementos con cierre opcional se retiran cuando cierra su padre.

### CSS

**Estilo de errores:** primer error con prefijo `CSS: line N: ...`.

**Comprobaciones:**

- Elimina comentarios `/* ... */` y reporta comentarios sin cerrar.
- Valida cadenas entrecomilladas con escapes y rechaza saltos de línea sin
  escapar.
- Verifica delimitadores `()`, `[]` y `{}` balanceados y rechaza bloques de
  selector vacíos.
- Exige que las declaraciones dentro de bloques tengan forma `property: value`
  con nombre de propiedad válido y valor no vacío.
- Acepta sentencias que empiezan con `@` como at-rules.

**Límites:**

- Solo el primer error.
- No valida selectores, valores de propiedades, preludios de at-rules ni
  declaraciones duplicadas.
- Las variables SCSS como `$var: red;` se rechazan como nombres de propiedad
  inválidos.
- No elimina comentarios de línea `//`.
- Un `url(data:...;base64,...)` sin comillas puede dividirse en los puntos y
  coma.
- Pensado como comprobación práctica de CSS, no como compilador de SCSS o LESS.

## Documentos

### Markdown

**Estilo de errores:** varios errores, en su mayoría `line N: ...`, más un
`missing level-1 heading (use '# Title')` final cuando corresponde.

**Comprobaciones:**

- Exige al menos un encabezado ATX de nivel 1 con texto no vacío.
- Rechaza encabezados ATX sin espacio después de los `#` y encabezados con más
  de seis `#`.
- Rechaza saltos de nivel de encabezado mayores que uno y anclas de encabezado
  duplicadas calculadas con `slugify`.
- Reconoce bloques de código cercados abiertos con tres o más comillas
  invertidas o tildes, exige una cerca de cierre coincidente e ignora el
  contenido interior.
- Rechaza tramos de código en línea sin cerrar y marcadores de énfasis sin
  cerrar para `*`, `**`, `_`, `__` y `~~` a lo largo de un párrafo.
- Ignora guiones bajos dentro de palabras, viñetas de lista con `*` y
  separadores temáticos al escanear énfasis.
- Reconoce tablas con barras estilo GitHub, comprueba cantidad de columnas
  consistente y exige una fila delimitadora después de la cabecera.
- Reconoce definiciones de referencia de enlace y notas al pie, rechaza
  definiciones duplicadas, reporta referencias sin resolver y reporta
  definiciones sin usar.
- Reconoce front matter YAML solo cuando la primera línea es exactamente `---`
  y una línea posterior es `---` o `...`; el contenido del front matter se
  omite.
- Marca caracteres de control distintos de la tabulación en una línea.

**Límites:**

- Exige un encabezado de nivel 1, lo que es más estricto que CommonMark.
- La detección de énfasis usa paridad de marcadores y no es un parser inline
  completo de CommonMark; puede producir falsos positivos o negativos con
  énfasis complejo.
- No reconoce bloques de código indentados.
- No soporta encabezados Setext ni enlaces de referencia abreviados.
- La detección de tablas exige una barra inicial en la columna cero.
- El orden de errores de definiciones sin usar no está garantizado porque las
  definiciones se guardan en un mapa hash.
- El front matter exige marcador de cierre; un `---` de apertura sin cierre se
  trata como separador temático sin error dedicado.
- `headings` y `heading_slugs` comparten las reglas de cercas con comillas
  invertidas o tildes y de front matter, y no reportan errores.

### reStructuredText

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Recolecta destinos de hipervínculo `.. _label:` con etiquetas normalizadas
  (espacios colapsados, minúsculas ASCII) y reporta etiquetas duplicadas.
- Resuelve roles `:ref:` y referencias terminadas en guion bajo (`name_`)
  contra las etiquetas recolectadas.
- Comprueba que las líneas de adorno de título con dos o más caracteres de
  puntuación repetidos sean al menos tan anchas como la línea de título
  anterior.

**Límites:**

- No valida directivas, roles, listas, tablas, listas de campos ni jerarquía
  de secciones.
- No empareja líneas superiores con subrayados.
- Cualquier palabra de prosa terminada en `_` puede tratarse como referencia.
- Las líneas omitidas incluyen directivas y líneas posteriores a adornos, lo
  que puede ocultar algunas comprobaciones de título.

### AsciiDoc

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Recolecta anclas de `[[id]]`, `[[id,text]]` y `[#id]` al inicio de línea y
  reporta anclas duplicadas.
- Resuelve referencias `<<target>>` y `xref:target[...]` contra las anclas.
- Rastrea bloques delimitados con una pila: tablas `|===` y líneas de cuatro o
  más caracteres idénticos de `- . * _ + / =`. Reporta bloques sin cerrar con
  su línea de apertura.
- Omite el contenido dentro de bloques de comentario `////` para el escaneo de
  delimitadores.

**Límites:**

- No valida encabezados, listas, entradas de atributos, inclusiones ni macros.
- Las anclas y referencias se siguen recolectando dentro de bloques de
  comentario y bloques de código/listado delimitados, lo que puede producir
  errores adicionales.
- Los delimitadores distintos de `|===` deben coincidir exactamente con la
  cadena completa del delimitador.
- Solo `////` exactamente activa el salto de bloque de comentario.

### Org

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Rastrea bloques `#+begin_<name>` y `#+end_<name>` sin distinguir mayúsculas
  y reporta nombres vacíos, cierres no coincidentes, cierres sin apertura y
  bloques sin cerrar.
- Recolecta anclas de `#+name:`, `:custom_id:` y `<<target>>` y reporta
  duplicados.
- Resuelve enlaces internos `[[#id][description]]` contra las anclas
  recolectadas.

**Límites:**

- No valida encabezados, palabras clave TODO, drawers de propiedades, tablas,
  marcas de tiempo ni contenido de bloques de código.
- Los enlaces a archivos externos y las URL se ignoran.
- Los nombres de anclas y destinos de enlaces distinguen mayúsculas.
- El parseo es por líneas; los marcadores dentro de bloques de ejemplo o
  verbatim se siguen interpretando.

### TeX

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Omite comentarios `%` y caracteres escapados.
- Rastrea pares `\begin{env}` y `\end{env}` y reporta desajustes, cierres sin
  apertura y entornos sin cerrar.
- Comprueba el balance general de `{` y `}`.
- Recolecta valores `\label{...}`, rechaza duplicados y resuelve referencias de
  `\ref`, `\eqref`, `\pageref`, `\autoref`, `\vref`, `\cref`, `\Cref` y
  `\nameref`, incluidas sus formas con asterisco.
- Rechaza nombres de etiqueta y referencia vacíos.

**Límites:**

- No valida clases de documento, paquetes, citas, `\input`/`\include`,
  definiciones de macros ni sintaxis matemática.
- No reconoce referencias `\hyperref[label]` ni listas separadas por comas
  dentro de un mismo comando de referencia; `\cref{a,b}` se comprueba como una
  sola etiqueta.
- Sin conciencia de entornos verbatim.
- Los nombres de etiqueta distinguen mayúsculas.

### Typst

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Comprueba cadenas con comillas dobles, escapes y cadenas multilínea.
- Omite comentarios de línea `//` y de bloque no anidados `/* ... */`.
- Verifica delimitadores `()`, `[]` y `{}` balanceados con ubicación de
  desajuste.
- Recolecta definiciones `<label>`, reporta duplicados y resuelve referencias
  `@label`.
- Recorta puntuación final de los nombres de referencia e ignora referencias
  precedidas por alfanuméricos o un punto.

**Límites:**

- No parsea marcado Typst, encabezados, matemáticas, semántica de código ni
  módulos.
- No reconoce bloques crudos con comillas invertidas, por lo que corchetes,
  comillas y etiquetas dentro de texto crudo se siguen escaneando.
- Cualquier texto que coincida con `<identifier>` puede tratarse como etiqueta.
- Los comentarios de bloque no se anidan.

### Texto plano

**Estilo de errores:** un error `line N: control character` por línea
afectada.

**Comprobaciones:**

- Marca cualquier carácter de control distinto de la tabulación en cualquier
  línea.
- Acepta archivos vacíos y finales de línea CRLF (porque `str::lines` elimina
  CRLF).

**Límites:**

- No comprueba longitud de línea, espacios finales, codificación ni ausencia de
  salto de línea final.
- Los caracteres de ancho cero y otros caracteres de formato Unicode no son
  caracteres de control y no se marcan.
- Un retorno de carro aislado dentro de una línea se marca.

## Build, multimedia y localización

### gettext PO

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Parsea entradas delimitadas por líneas en blanco con comentarios `#` y
  palabras clave `msgctxt`, `msgid`, `msgid_plural`, `msgstr` y `msgstr[N]`.
- Soporta líneas de continuación entrecomilladas y escapes `\n`, `\t`, `\r`,
  `\\` y `\"`.
- Rechaza palabras clave desconocidas, palabras clave duplicadas dentro de una
  entrada y mensajes duplicados con clave `(msgctxt, msgid)`.
- Exige `msgstr` para entradas singulares e índices `msgstr[N]` contiguos desde
  0 con al menos dos formas para entradas plurales.
- Comprueba igualdad de conjuntos de marcadores entre formas fuente y
  traducción.

**Límites:**

- No valida cabeceras PO, `Plural-Forms`, juegos de caracteres ni campos de
  idioma.
- Los comentarios, incluidas marcas fuzzy y obsoletas, se omiten sin
  comprobaciones semánticas.
- La comparación de marcadores usa especificadores exactos como conjunto; los
  marcadores con nombre pueden colapsar al mismo token y no se comprueban
  repeticiones ni orden.
- Las secuencias de escape desconocidas se aceptan sin la barra invertida.
- El texto después de una comilla de cierre en la misma línea se ignora.

### BibTeX

**Estilo de errores:** primer error con prefijo `BibTeX: line N: ...`.

**Comprobaciones:**

- Parsea entradas `@type{...}` y `@type(...)` con llaves o paréntesis
  balanceados.
- Omite entradas `comment`, `string` y `preamble` como bloques balanceados.
- Valida claves de cita: no vacías, sin `{}()="` ni espacios, y únicas
  (cadenas exactas que distinguen mayúsculas).
- Valida pares `field = value` separados por comas, reporta campos duplicados
  (nombres de campo en minúsculas) y soporta valores con llaves, entrecomillados,
  identificadores desnudos y concatenados.

**Límites:**

- No valida tipos de entrada, campos obligatorios ni semántica de valores.
- No expande macros `@string`, no resuelve crossrefs ni comprueba citas.
- Los escapes con barra invertida no se manejan dentro del parseo balanceado o
  entrecomillado.
- Reporta solo el primer error.

### Dockerfile

**Estilo de errores:** varios errores `line N: ...` usando la primera línea de
la instrucción lógica, más `Dockerfile has no FROM instruction` cuando
corresponde.

**Comprobaciones:**

- Une líneas de continuación con barra invertida, omite líneas vacías y
  comentarios `#`.
- Exige que la instrucción sea una de las instrucciones reconocidas de
  Dockerfile.
- Exige al menos una instrucción `FROM` y rechaza instrucciones que no sean
  `FROM`, `ARG` ni `ONBUILD` antes del primer `FROM`.
- Exige una imagen después de `FROM`, un alias después de `AS` y rechaza
  alias de etapa duplicados (sin distinguir mayúsculas).
- Comprueba referencias `--from=` de `COPY` y `ADD` contra índices o nombres de
  etapas anteriores.

**Límites:**

- No valida sintaxis de argumentos, flags, formas JSON o shell, heredocs,
  expansión de variables ni directivas del parser.
- No elimina comentarios `#` en línea de las instrucciones.
- Una línea en blanco después de una barra invertida final termina la
  instrucción continuada.
- La detección de continuación con barra invertida es ingenua y no entiende
  comillas.
- Reporta una sola vez el error de `FROM` faltante y acumula los demás errores
  estructurales.

### Unified diff

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Valida cabeceras de hunk con forma `@@ -a[,b] +c[,d] @@`.
- Comprueba que las líneas del cuerpo del hunk empiecen con espacio, `-`, `+`
  o `\`.
- Rastrea las cantidades declaradas de líneas antiguas y nuevas y reporta
  líneas sobrantes o cantidades incumplidas al final de la entrada.

**Límites:**

- No valida cabeceras `---`, `+++`, `diff --git`, `index` ni rutas de archivo.
- No comprueba orden de hunks, consistencia de rangos ni aplicación real del
  parche.
- Texto arbitrario sin cabeceras de hunk no produce errores.
- Una línea vacía dentro de un hunk es un error; una línea de contexto en
  blanco necesita un espacio inicial.
- Cuando las cantidades declaradas llegan a cero, líneas extra con aspecto de
  cuerpo pueden ignorarse como texto fuera de hunk.

### SRT

**Estilo de errores:** varios errores `line N: ...`.

**Comprobaciones:**

- Parsea bloques de subtítulos separados por líneas en blanco con un índice
  numérico que se espera empiece en 1 y aumente secuencialmente.
- Exige una línea de tiempos con `-->` en formato `HH:MM:SS,mmm` (también se
  acepta punto como separador de milisegundos).
- Exige tiempo de inicio anterior al de fin y tiempos de inicio no decrecientes
  entre subtítulos.
- Exige al menos una línea de texto no vacía por subtítulo.

**Límites:**

- No comprueba solapamiento entre el fin anterior y el inicio siguiente.
- No valida marcado, estilos ni posicionamiento del texto de subtítulos.
- Los tokens sobrantes después del tiempo de fin (como coordenadas) se
  ignoran.
- Después de un índice inesperado, el índice esperado se reinicia al valor
  encontrado más uno, por lo que un salto reporta solo un error.
- Los archivos vacíos se aceptan.

### WebVTT

**Estilo de errores:** `missing WEBVTT header` para entrada vacía o
`line 1: missing WEBVTT header` para cabecera incorrecta; los demás errores usan
`line N: ...`.

**Comprobaciones:**

- Exige que la primera línea no vacía empiece con `WEBVTT` (distinguiendo
  mayúsculas).
- Trata las líneas no vacías posteriores a la cabecera hasta la primera línea en
  blanco como metadatos de cabecera.
- Omite bloques `NOTE`, `STYLE` y `REGION` hasta una línea en blanco.
- Acepta un identificador de cue opcional seguido de una línea de tiempos.
- Valida tiempos con milisegundos con punto, ya sea `MM:SS.mmm` o
  `HH:MM:SS.mmm`, inicio anterior al fin e inicios de cue no decrecientes.

**Límites:**

- No exige texto de payload en el cue.
- No valida identificadores de cue, ajustes, contenido de style o region ni
  metadatos de cabecera.
- Se permite igualdad de tiempo de inicio entre cues consecutivos.
- Si no hay línea en blanco después de la cabecera, todas las líneas no vacías
  posteriores se consumen como metadatos de cabecera.
- `NOTE` seguido de tabulación en lugar de espacio no se reconoce como bloque
  de nota.

### iCalendar

**Estilo de errores:** varios errores `line N: ...`, más
`missing VCALENDAR component` cuando no hay calendario.

**Comprobaciones:**

- Despliega líneas de continuación que empiezan con espacio o tabulación y
  elimina CR.
- Valida sintaxis de propiedades (nombre, parámetros, dos puntos) y rechaza
  nombres o parámetros de propiedad vacíos o inválidos.
- Rastrea componentes `BEGIN` y `END` sin distinguir mayúsculas y reporta
  nombres vacíos, cierres no coincidentes, propiedades fuera de componentes y
  componentes sin cerrar.
- Exige `VCALENDAR` con `VERSION` y `PRODID`, con `VERSION` igual a `2.0` y
  `PRODID` no vacío.
- Exige propiedades por componente: `UID`, `DTSTAMP` y `DTSTART` para eventos;
  `UID` y `DTSTAMP` para tareas y diarios; `ACTION` y `TRIGGER` para alarmas;
  `TZID` para zonas horarias.
- Exige valores `UID` no vacíos y únicos globalmente, y valores `DTSTAMP` en
  UTC (con `Z`).
- Valida sintaxis de fecha y fecha-hora para `DTSTART`, `DTEND`, `DUE`,
  `CREATED` y `LAST-MODIFIED`, incluyendo rangos de mes, día, hora, minuto y
  segundo.

**Límites:**

- No valida fechas reales de calendario más allá de los rangos de campos.
- No valida orden entre `DTSTART`, `DTEND` o `DTSTAMP`.
- No valida `RRULE`, `TZID`, `ATTENDEE`, `ORGANIZER`, valores de alarma ni
  escapes de texto.
- El parseo de parámetros no respeta comillas, por lo que valores
  entrecomillados con `;` se rechazan.
- Las propiedades personalizadas directas en `VCALENDAR` fuera de la lista
  permitida se rechazan.
- Los errores de propiedad obligatoria se atribuyen a la línea `END`.

## Lenguajes de consulta y esquemas

### GraphQL

**Estilo de errores:** primer error con prefijo `GraphQL: line N: ...`.

**Comprobaciones:**

- Analiza léxicamente comentarios, nombres, números, cadenas, cadenas de
  bloque, puntuación y marcadores de variable.
- Parsea definiciones ejecutables: operaciones (`query`, `mutation`,
  `subscription`), conjuntos de selección abreviados, fragmentos, definiciones
  de variables, fragmentos con nombre y fragmentos en línea.
- Parsea definiciones de sistema de tipos: `type`, `interface`, `input`,
  `enum`, `scalar`, `union`, `schema`, `directive` y `extend`.
- Rechaza operaciones, fragmentos, definiciones de tipo, campos en una lista de
  campos, valores de enum, argumentos y variables duplicados.
- Rechaza expansiones de fragmento no definidas.
- Valida conjuntos de selección, listas de argumentos, valores, listas y
  objetos.

**Límites:**

- No resuelve tipos, campos ni directivas contra un esquema.
- No detecta ciclos de fragmentos ni comprueba uso de variables.
- Los números se analizan léxicamente de forma permisiva.
- Las cadenas pueden contener saltos de línea sin escapar.
- Algunas palabras clave y extensiones se parsean con reglas relajadas, como
  campos sin tipo en definiciones `type` y valores de enum `true`, `false` y
  `null` repetidos.
- Reporta solo el primer error, salvo que la resolución de fragmentos se
  ejecuta después del parseo.

### SQL

**Estilo de errores:** primer error con prefijo `SQL: line N: ...`.

**Comprobaciones:**

- Analiza léxicamente comentarios `--`, comentarios anidados `/* ... */`,
  cadenas e identificadores entrecomillados, identificadores entre corchetes,
  palabras y puntuación.
- Divide sentencias en puntos y coma fuera de paréntesis y corchetes.
- Verifica delimitadores `()` y `[]` balanceados.
- Exige que cada sentencia empiece con una palabra clave reconocida.
- Exige que `SELECT` tenga una expresión de proyección y, cuando hay `FROM`,
  una expresión de tabla después.

**Límites:**

- No parsea gramática SQL, cláusulas, expresiones, joins ni sintaxis de
  dialectos.
- No valida identificadores, tablas, columnas ni tipos.
- Solo rastrea `()` y `[]`, no `{}`.
- Solo revisa el primer token y unas pocas condiciones de `SELECT`/`FROM`; las
  demás sentencias se aceptan una vez reconocida su primera palabra clave.
- El punto y coma es opcional para la sentencia final.

### Protocol Buffers

**Estilo de errores:** primer error con prefijo `protobuf: line N: ...` (notar
el prefijo en minúsculas).

**Comprobaciones:**

- Analiza léxicamente comentarios, cadenas, números, identificadores y
  puntuación.
- Parsea declaraciones `syntax = "proto2"` o `"proto3"`, `edition`, `package`,
  `import`, `option`, `message`, `enum`, `service`, `extend` y `oneof`.
- Rastrea ámbitos de tipos anidados y rechaza nombres de tipo, campos, nombres
  de valor de enum y nombres de método RPC duplicados.
- Valida números de campo: deben estar en el rango `1..=536870911` y no estar
  en el rango reservado `19000..=19999`.
- Rechaza números de campo duplicados dentro de un mensaje, oneof o bloque
  extend.
- Rechaza campos `required` en mensajes proto3.
- Exige que el primer valor de enum en proto3 sea cero.
- Parsea tipos `map<key, value>` y tipos de petición/respuesta RPC.

**Límites:**

- No resuelve referencias de mensaje, enum, servicio ni tipo.
- No valida importaciones, paquetes, rangos reservados ni contenido de
  opciones.
- No valida valores de `edition` ni aplica semántica de ediciones.
- No valida tipos de clave de map, opciones de campo ni límites de streaming
  RPC.
- No comprueba valores numéricos duplicados de enum.
- `syntax` puede aparecer después de otras declaraciones; las declaraciones
  anteriores usan valores por defecto estilo proto2.
- Reporta solo el primer error.

## Cómo elegir un validador

Usá la referencia de formatos de arriba para fijar expectativas:

- Usá los validadores estructurados (OpenAPI, AsyncAPI, JSON Schema) para
  comprobaciones de sanidad de contratos y verificación de `$ref` locales, no
  para compilación completa de esquemas.
- Usá JSON, JSONC, JSON5, TOML, YAML y JSON Lines para retroalimentación a
  nivel de parseo; sus parsers son deliberadamente livianos.
- Usá Markdown, reStructuredText, AsciiDoc, Org, TeX y Typst para higiene de
  documentos y comprobaciones de referencias locales.
- Usá Dockerfile, unified diff, SRT, WebVTT e iCalendar para comprobaciones
  estructurales antes de pasar archivos a herramientas posteriores.
- Usá GraphQL, SQL y Protocol Buffers para comprobaciones léxicas y
  estructurales locales; no reemplazan compiladores completos ni validadores de
  esquemas.
