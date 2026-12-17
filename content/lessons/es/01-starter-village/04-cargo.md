---
title: "Cargo, tu mochila"
summary: "Crear, compilar y ejecutar proyectos con Cargo."
zone: 1
order: 4
xp: 40
exercises: [cargo-run-quiz, cargo-toml-quiz]
---

Compilar con `rustc` sirve para un archivo, pero los programas reales tienen muchos archivos y usan código de otras personas. Para eso está **Cargo**, el gestor de proyectos de Rust. Se instaló junto con rustup.

## Un proyecto nuevo

```sh
cargo new aventura
cd aventura
```

Cargo crea esta estructura:

```text
aventura/
├── Cargo.toml
└── src/
    └── main.rs
```

- `src/main.rs` ya trae un "Hello, world!".
- `Cargo.toml` describe el proyecto: nombre, versión, edición de Rust y **dependencias** (bibliotecas de otras personas, llamadas *crates*).

```toml
[package]
name = "aventura"
version = "0.1.0"
edition = "2024"

[dependencies]
```

## Los comandos que más usarás

| Comando | Qué hace |
| --- | --- |
| `cargo run` | Compila (si hace falta) y ejecuta el programa. |
| `cargo build` | Solo compila. El ejecutable queda en `target/debug/`. |
| `cargo check` | Comprueba que el código compila, sin crear el ejecutable. Es el más rápido. |
| `cargo test` | Ejecuta las pruebas (`#[test]`). Los retos de código de este curso usan pruebas así. |
| `cargo build --release` | Compila con optimizaciones, para la versión final. |

Desde ahora, cuando programes en tu ordenador, usa `cargo run` en lugar de `rustc`.

## Misión

Responde a las preguntas sobre Cargo.
