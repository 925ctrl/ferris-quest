---
title: "Crates, paquetes y dependencias"
summary: "Crates binarios y de biblioteca, Cargo.toml, dependencias de crates.io y versiones semver."
zone: 8
order: 4
xp: 70
exercises: [crate-quiz, semver-quiz, semver-check]
---

Rust no trae de serie todo lo que necesitarás: no hay números aleatorios, ni servidores web, ni lectura de JSON en la biblioteca estándar. Eso viene en **crates** que escribe la comunidad y que Cargo descarga por ti. En esta lección vemos qué es exactamente un crate y cómo se usan los de otros.

## Crate y paquete

- Un **crate** es la unidad que compila `rustc`: un árbol de módulos con una raíz. Hay dos clases:
  - **binario**: tiene `fn main` y se convierte en un programa que se ejecuta. Su raíz es `src/main.rs`.
  - **biblioteca** (*library*): no tiene `main`; ofrece funciones y tipos para que otros los usen. Su raíz es `src/lib.rs`.
- Un **paquete** (*package*) es lo que crea `cargo new`: una carpeta con un `Cargo.toml`. Puede tener una biblioteca como mucho y todos los binarios que quiera.

```text
herreria/
├── Cargo.toml
└── src/
    ├── lib.rs        ← crate biblioteca `herreria`
    ├── main.rs       ← crate binario `herreria`
    └── bin/
        └── forja.rs  ← otro binario: `cargo run --bin forja`
```

Un patrón muy común: casi todo el código va en `lib.rs`, y `main.rs` es cortito y usa la biblioteca como si fuera de otro: `use herreria::forjar;`. Así la lógica se puede probar con tests y reutilizar.

Los nombres de los crates usan guiones bajos en el código: un paquete llamado `mi-taller` se usa como `mi_taller::...`.

## Añadir dependencias

Los crates públicos viven en [crates.io](https://crates.io). Para usar uno, se añade a la sección `[dependencies]` de `Cargo.toml`, a mano o con un comando:

```sh
cargo add rand
```

```toml
[package]
name = "herreria"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = "0.9.1"
serde = { version = "1.0.219", features = ["derive"] }
```

En el próximo `cargo build`, Cargo descarga los crates (y las dependencias de esos crates), los compila y los deja listos para `use rand::...` en tu código. No hay que instalar nada más.

Algunos crates tienen **features**: partes opcionales que se activan solo si las pides, como `derive` en `serde`. Así no compilas lo que no usas.

## Versiones semver

Los crates numeran sus versiones con **semver**: `MAYOR.MENOR.PARCHE`, por ejemplo `1.4.2`.

- **PARCHE** sube al arreglar fallos sin cambiar nada de lo público.
- **MENOR** sube al añadir cosas nuevas sin romper las que había.
- **MAYOR** sube cuando se rompe algo: código que antes compilaba puede dejar de hacerlo.

Cuando escribes `rand = "0.9.1"`, Cargo no lo lee como «exactamente la 0.9.1», sino como «la 0.9.1 **o cualquier versión compatible** más nueva». Se llama requisito *caret* (también se puede escribir `"^0.9.1"`). Compatible quiere decir: no cambia el primer número que no sea cero.

| Requisito | Acepta | No acepta |
| --- | --- | --- |
| `1.4.2` | `1.4.2`, `1.4.9`, `1.7.0` | `1.4.1`, `2.0.0` |
| `0.9.1` | `0.9.1`, `0.9.5` | `0.9.0`, `0.10.0` |
| `0.0.3` | solo `0.0.3` | `0.0.4` |

Las versiones `0.x` se tratan con más cuidado porque, por convención, antes de la `1.0` cada versión menor puede romper cosas.

## `Cargo.lock`

Si el requisito acepta muchas versiones, ¿cuál se usa? La primera vez, Cargo elige la **más nueva compatible** y la apunta en `Cargo.lock`. Desde ese momento usa esa, aunque salgan otras, para que el proyecto compile igual hoy y dentro de un año. Con `cargo update` le pides que vuelva a elegir la más nueva compatible.

- En un **programa** (binario), `Cargo.lock` se guarda en git: todos usan exactamente las mismas versiones.
- En una **biblioteca** también se puede guardar, pero quien la use resolverá las versiones a su manera.

## Perfiles: debug y release

`cargo build` compila en modo **debug**: rápido de compilar, lento al ejecutar, con comprobaciones extra (como el panic por desbordamiento de enteros). `cargo build --release` optimiza: tarda más en compilar y el programa va mucho más rápido. El código puede saber en qué modo está:

```rust
fn main() {
    if cfg!(debug_assertions) {
        println!("modo debug: comprobaciones extra activadas");
    } else {
        println!("modo release");
    }
}
```

## Misión

Dos preguntas y un comprobador de versiones semver, como el que usa Cargo para elegir.
