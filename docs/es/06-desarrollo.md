# Desarrollo

## Cadena de herramientas

- Rust 1.97.0 (edición 2024).
- Comandos `cargo` estándar; sin herramientas de build externas ni
  dependencias.
- El crate debe seguir siendo `std` puro, sin entrada/salida, acceso a red ni
  código inseguro.

## Estructura del repositorio

```text
reviewers/
├── .github/
│   ├── dependabot.yml
│   ├── ISSUE_TEMPLATE/
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── CHANGELOG.md
├── CODE_OF_CONDUCT.md
├── CONTRIBUTING.md
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
├── SECURITY.md
├── docs/
│   ├── README.md
│   ├── en/
│   └── es/
├── examples/
│   ├── markdown_slugs.rs
│   └── validate_file.rs
├── scripts/
│   └── ci.sh
├── tests/
│   └── robustness.rs
└── src/
    ├── changelog.rs
    ├── counts.rs
    ├── editorconfig.rs
    ├── hygiene.rs
    ├── imports.rs
    ├── lib.rs
    ├── platform/
    │   ├── mod.rs
    │   ├── unix/mod.rs
    │   └── windows/mod.rs
    └── formats/
        ├── mod.rs
        ├── links.rs
        ├── util.rs
        ├── md/
        ├── env/
        └── <format>/mod.rs
```

- Las convenciones de rutas del host (separadores de directorio usados al
  resolver especificadores de import) viven bajo `src/platform/<os>/`;
  `platform/mod.rs` selecciona el backend del target (`unix/` para Linux, macOS
  y otros Unix; `windows/` para Windows). Validadores y helpers de texto se
  mantienen independientes del SO.

## Comprobaciones locales

Ejecutá el script de validación local antes de abrir un pull request o
etiquetar una versión:

```bash
bash scripts/ci.sh
```

Ejecuta formato, Clippy, tests, verificación de empaquetado, el chequeo de cero
dependencias y la auditoría de RustSec cuando `cargo-audit` está instalado. Las
órdenes individuales son:

```bash
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo package --locked --allow-dirty
```

Para la compuerta de seguridad usada en CI, instalá y ejecutá la auditoría de
RustSec:

```bash
cargo install --locked cargo-audit
cargo audit
```

`cargo test --locked` incluye `tests/robustness.rs`, una prueba determinista de
robustez/seguridad que ejecuta todos los validadores y helpers puros sobre
cadenas adversarias y entrada UTF-8 pseudoaleatoria y verifica que ninguno
entre en pánico.

Mientras haya cambios sin confirmar en el árbol de trabajo,
`cargo package --allow-dirty` realiza el empaquetado y la compilación de
verificación sin exigir un estado git limpio. El flujo de CI ejecuta las
variantes con lockfile sobre un checkout limpio.

Órdenes adicionales útiles:

```bash
cargo test --doc
cargo build --examples
cargo run --example validate_file -- README.md
cargo run --example markdown_slugs
cargo doc --no-deps --open
```

## Integración continua

`.github/workflows/ci.yml` se ejecuta para pull requests dirigidos a `dev` o
`main` y para pushes a `main`:

- `fmt`, `clippy`, `test` y `package` con la cadena de herramientas fijada del
  MSRV en Ubuntu.
- `test --locked` en Ubuntu, macOS y Windows con la cadena de herramientas del
  MSRV (incluida la prueba determinista de robustez).
- `test --locked` con Rust estable en Linux.

`.github/workflows/security.yml` se ejecuta para pull requests dirigidos a
`dev` o `main` y para pushes a `main`; verifica que el crate siga sin
dependencias externas y ejecuta `cargo audit` contra la base de avisos de
RustSec. Ambos badges del README apuntan a `main`. El flujo de publicación
sigue siendo manual (`workflow_dispatch`).

Dependabot está configurado para actualizaciones de Cargo y GitHub Actions.

## Agregar o cambiar un formato

1. Creá o editá `src/formats/<format>/mod.rs` con un punto de entrada
   `pub fn validate(text: &str) -> Vec<String>` y pruebas unitarias en
   `#[cfg(test)]`.
2. Registrá el módulo en `src/formats/mod.rs` y agregá una variante a
   `DocFormat`.
3. Actualizá todos los metadatos del formato:
   - `DocFormat::ALL`, manteniendo correcto el orden de detección.
   - `DocFormat::as_str`.
   - `DocFormat::extensions`.
   - `special_filename` cuando apliquen nombres de archivo conocidos.
   - Alias de `parse_format`.
   - La rama de despacho de `validate`.
4. Agregá pruebas de detección, parseo y validación. Actualizá las pruebas de
   detección existentes si cambiaron extensiones o nombres de archivo.
5. Actualizá ambas versiones de idioma de la referencia de formatos y, si hace
   falta, la referencia de la API.
6. Actualizá `CHANGELOG.md` bajo `Unreleased`.

## Convenciones de validadores

- Nunca entrar en pánico con entrada mal formada; devolver una cadena de error.
- Reportar números de línea base 1 cuando sea posible.
- Mantener los mensajes en inglés y lo suficientemente específicos para actuar
  sobre ellos.
- Conservar el estilo de error existente del formato: los parsers de primer
  error devuelven un solo error con prefijo, mientras los escáneres
  estructurales acumulan errores.
- No agregar crates externos, lecturas de archivos, consultas de entorno ni
  código inseguro.
- Mantener los validadores independientes; los helpers compartidos van en
  `src/formats/util.rs` o en el módulo `md` cuando forman parte de la API
  pública.

## Convenciones de documentación

- La documentación en inglés vive en `docs/en/` y la de español en `docs/es/`.
- Los archivos correspondientes deben mantenerse alineados en estructura y
  contenido.
- Actualizá `docs/README.md` y el `README.md` raíz al agregar o renombrar
  páginas.
- Los ejemplos de código deben usar solo `std` y la API pública de este crate.

## Proceso de publicación

1. Actualizá la versión en `Cargo.toml` y mové las entradas relevantes de
   `CHANGELOG.md` de `Unreleased` a la nueva versión con la fecha de
   publicación.
2. Ejecutá todas las comprobaciones locales, incluyendo `cargo package`.
3. Confirmá los cambios de publicación y creá una etiqueta `vX.Y.Z` sobre
   `main`.
4. Configurá el secreto del repositorio `CARGO_REGISTRY_TOKEN` con un token de
   crates.io que tenga permiso de publicación para `reviewers`.
5. Ejecutá el flujo `Publish to crates.io` desde `main` con la etiqueta como
   entrada. El flujo verifica que la etiqueta apunte al commit de main, coincide
   con la versión de `Cargo.toml`, ejecuta las pruebas con lockfile, empaqueta y
   publica con `cargo publish --locked`.
6. Verificá la nueva versión y la documentación en crates.io y docs.rs.

La publicación manual también es posible con un login local:

```bash
cargo login
cargo publish --locked
```

Publicá solo desde un commit etiquetado que coincida con la versión del crate y
que tenga CI en verde. El changelog, el README y ambos idiomas de la
documentación deben estar actualizados antes de publicar.

## Políticas del repositorio

- `CONTRIBUTING.md` describe las expectativas de contribución y revisión.
- `CODE_OF_CONDUCT.md` define las expectativas de comportamiento comunitario.
- `SECURITY.md` explica el reporte privado de vulnerabilidades y el modelo de
  amenazas.
- `.github/ISSUE_TEMPLATE/` contiene formularios de reporte de bug y solicitud
  de funcionalidad.
- `.github/pull_request_template.md` enumera la lista de verificación.
