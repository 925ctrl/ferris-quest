---
title: "Workspaces"
summary: "Varios paquetes que crecen juntos: un Cargo.lock, una carpeta target y dependencias por ruta."
zone: 8
order: 5
xp: 60
exercises: [ws-quiz, ws-path-quiz, ws-build-order]
---

Cuando un proyecto crece mucho, un solo paquete se queda pequeño. Por ejemplo, un juego puede tener el motor, el servidor, el editor de niveles y una biblioteca común que usan los tres. Podrías hacer cuatro proyectos sueltos, pero tendrías cuatro `Cargo.lock` que se desincronizan y compilarías las mismas dependencias cuatro veces. Para eso existen los **workspaces**.

## Un workspace

Un workspace es una carpeta con un `Cargo.toml` especial, que no describe un paquete sino una **lista de miembros**:

```text
taller/
├── Cargo.toml          ← el del workspace
├── Cargo.lock          ← uno solo para todos
├── target/             ← una sola carpeta de compilación
├── common/
│   ├── Cargo.toml
│   └── src/lib.rs
├── server/
│   ├── Cargo.toml
│   └── src/main.rs
└── editor/
    ├── Cargo.toml
    └── src/main.rs
```

```toml
[workspace]
resolver = "3"
members = ["common", "server", "editor"]
```

`resolver = "3"` elige el algoritmo moderno con el que Cargo resuelve versiones; es el que usan los paquetes de la edición 2024. Cada miembro es un paquete normal, con su propio `Cargo.toml`. Lo que comparten es:

- **Un solo `Cargo.lock`**: todos usan exactamente las mismas versiones de cada dependencia.
- **Una sola carpeta `target/`**: si `server` y `editor` usan `serde`, se compila una vez.

## Dependencias por ruta

Para que `server` use la biblioteca `common` del mismo workspace, se declara con `path` en vez de una versión de crates.io:

```toml
[package]
name = "server"
version = "0.1.0"
edition = "2024"

[dependencies]
common = { path = "../common" }
```

Y en el código de `server` se usa como cualquier otro crate: `use common::...`. Si el nombre de un paquete lleva guiones, como `game-common`, en el código se escribe con guion bajo: `game_common`. Cargo compila primero `common` y después `server`, porque uno depende del otro.

## Dependencias compartidas

Si varios miembros usan el mismo crate, puedes escribir su versión una sola vez en el workspace y heredarla:

```toml
[workspace]
resolver = "3"
members = ["common", "server", "editor"]

[workspace.dependencies]
serde = { version = "1.0.219", features = ["derive"] }
```

```toml
[dependencies]
serde = { workspace = true }
```

Así, al subir de versión, cambias una línea y no una por miembro.

## Comandos en un workspace

Desde la carpeta raíz, los comandos actúan sobre todos los miembros, y con `-p` (de *package*) eliges uno:

```sh
cargo build              # compila todos los miembros
cargo test               # pasa los tests de todos
cargo run -p server      # ejecuta el binario de `server`
cargo test -p common     # solo los tests de `common`
```

## ¿Cuándo usar un workspace?

Cuando tienes varios crates que se cambian a la vez y quieres que compartan versiones. Para empezar, un paquete con `lib.rs` y `main.rs` es suficiente; cuando una parte tenga vida propia (un servidor y un cliente, un motor y sus herramientas), es el momento de partirla en miembros.

## Misión

Dos preguntas y el planificador de compilación del taller: en qué orden se construyen los miembros.
