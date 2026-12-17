---
title: "Instalar Rust"
summary: "rustup, rustc y tu primer programa compilado en tu ordenador."
zone: 1
order: 2
xp: 30
exercises: [install-rustup-quiz, install-compile-quiz]
---

Los retos de este curso se ejecutan en el navegador, pero tarde o temprano querrás Rust en tu ordenador. Se instala con **rustup**, el instalador oficial.

## rustup

En macOS o Linux abre una terminal y ejecuta:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

En Windows descarga `rustup-init.exe` desde [rustup.rs](https://rustup.rs) y sigue los pasos.

rustup instala tres herramientas:

- `rustc`: el compilador;
- `cargo`: el gestor de proyectos (lo verás en la misión 4);
- `rustup`: sirve para actualizar Rust (`rustup update`) o instalar otras versiones.

Comprueba que todo funciona:

```sh
rustc --version
```

Si ves algo como `rustc 1.100.1`, ¡ya tienes Rust!

## Compilar a mano

Crea un archivo llamado `main.rs` con este contenido:

```rust
fn main() {
    println!("¡Compilado en mi ordenador!");
}
```

Compílalo y ejecútalo:

```sh
rustc main.rs
./main
```

`rustc` crea un programa ejecutable llamado `main` (`main.exe` en Windows). Puedes ejecutarlo todas las veces que quieras sin volver a compilar. Si cambias el código, tienes que compilar otra vez.

## Misión

Responde a las preguntas para seguir el camino.
