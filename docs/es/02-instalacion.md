# Instalación

## Requisitos

- Rust 1.97.0 o superior.
- Soporte de edición 2024 (incluido en Rust 1.85 y posteriores; el MSRV del
  crate está fijado en 1.97.0).
- Un objetivo con biblioteca estándar. Actualmente el crate requiere `std`; no
  se soporta `no_std`.

No hay bibliotecas del sistema, cadenas de herramientas de C ni servicios en
tiempo de ejecución que instalar. El crate no tiene dependencias externas.

## Agregar la dependencia

Con Cargo:

```bash
cargo add reviewers
```

O editando `Cargo.toml` directamente:

```toml
[dependencies]
reviewers = "0.1.0"
```

El crate expone únicamente una librería; no tiene binario ni flags de features
para configurar.

## Verificar la instalación

Creá un programa o prueba pequeño que use la API pública:

```rust
use reviewers::{DocFormat, parse_format, validate};

fn main() {
    let format = parse_format("md").expect("md is a known format");
    assert_eq!(format, DocFormat::Markdown);

    let errors = validate(format, "# Title\n\nHello.\n");
    assert!(errors.is_empty());
}
```

Ejecutalo con `cargo run` o colocalo dentro de una prueba.

## Documentación local

Generá y abrí las páginas de rustdoc de la versión instalada del crate:

```bash
cargo doc --no-deps --open
```

La referencia publicada de la API está disponible en
<https://docs.rs/reviewers>.

## Versión mínima soportada de Rust

El MSRV es 1.97.0. Está declarado en `Cargo.toml` como
`rust-version = "1.97.0"` y se comprueba en el flujo de integración continua.
Subir el MSRV se considera un cambio menor y se anota en el changelog.

## Actualizar versiones

Seguimos versionado semántico:

- Las versiones de parche (`0.1.x`) corrigen errores de validación, falsos
  positivos o falsos negativos sin cambiar la API pública.
- Las versiones menores (`0.x.0`) agregan formatos, alias o elementos de API de
  forma compatible hacia atrás mientras el crate esté por debajo de 1.0.
- Los cambios incompatibles de API se reservan para versiones mayores cuando el
  crate llegue a `1.0.0`, o se documentan claramente en el changelog antes de
  ese punto.
