---
title: "Proyectos finales"
summary: "Cuatro proyectos de verdad para hacer en tu máquina con Cargo, con hitos, pistas y una lista para saber cuándo están terminados."
zone: 12
order: 9
xp: 150
exercises: []
---

Has llegado muy lejos: desde `println!` hasta macros, `unsafe`, async y arquitectura. Pero a programar se aprende **programando proyectos**, no ejercicios. Un ejercicio tiene una solución y tests que alguien escribió por ti; un proyecto te obliga a decidir la estructura, a equivocarte, a leer documentación de crates y a terminar algo que funciona de punta a punta.

Esta lección no tiene ejercicios en el navegador. Elige **al menos uno** de estos proyectos, hazlo en tu máquina con `cargo new`, y cuando cumpla su lista, márcala como completada.

## Cómo trabajar

- Un repositorio de git por proyecto, con commits pequeños.
- Tests desde el principio: `cargo test` en verde antes de cada commit.
- `cargo clippy` y `cargo fmt` sin avisos.
- Un `README.md` que explique qué hace y cómo se usa.
- Empieza por lo más simple que funcione de punta a punta y ve añadiendo. Un proyecto pequeño terminado vale más que uno enorme a medias.

## Proyecto 1: `busca`, un buscador de texto

Una herramienta de línea de comandos que busca un texto en archivos, al estilo de `grep`.

```text
busca [--ignore-case] [--count] <texto> <archivo>...
```

Hitos:

1. Buscar en un archivo e imprimir las líneas que coinciden, con su número de línea.
2. Varios archivos: cada línea va precedida de `archivo:línea:`.
3. Opciones `--ignore-case` y `--count` (solo cuántas coincidencias por archivo).
4. Errores claros: archivo que no existe, sin argumentos (mostrar la ayuda), código de salida distinto de 0 si algo falla.
5. Extra: recorrer carpetas de forma recursiva; buscar en paralelo con threads (zona 9).

Así puede empezar el análisis de argumentos, separado de la entrada y salida para poder probarlo:

```rust
use std::env;

#[derive(Debug, PartialEq)]
struct Options {
    pattern: String,
    files: Vec<String>,
    ignore_case: bool,
    count: bool,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut ignore_case = false;
    let mut count = false;
    let mut rest = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--ignore-case" => ignore_case = true,
            "--count" => count = true,
            flag if flag.starts_with("--") => return Err(format!("opción desconocida: {flag}")),
            _ => rest.push(arg.clone()),
        }
    }
    let (pattern, files) = rest.split_first().ok_or("falta el texto a buscar")?;
    if files.is_empty() {
        return Err("falta al menos un archivo".to_string());
    }
    Ok(Options { pattern: pattern.clone(), files: files.to_vec(), ignore_case, count })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(options) => println!("{options:?}"),
        Err(e) => println!("uso: busca [--ignore-case] [--count] <texto> <archivo>...\n{e}"),
    }
}
```

Crates que te pueden servir cuando quieras ir más allá: **clap** (argumentos), **anyhow** (errores), **walkdir** (carpetas).

## Proyecto 2: `cofre`, un almacén clave-valor persistente

Una pequeña base de datos que guarda pares clave-valor y sobrevive a que cierres el programa.

```text
cofre set <clave> <valor>
cofre get <clave>
cofre rm <clave>
```

Hitos:

1. Un `HashMap<String, String>` en memoria, con su API (`set`, `get`, `remove`) y tests.
2. Persistencia con un **log**: cada operación se añade al final de un archivo; al arrancar, se lee el log y se reconstruye el mapa.
3. Compactación: cuando el log crece mucho, reescribirlo con solo el estado actual (escribe en un archivo nuevo y renómbralo, para no perder datos si se corta a medias).
4. Errores bien diseñados (lección 6): archivo corrupto, línea mal formada, con el número de línea.
5. Extra: un puerto `Storage` (lección 7) con un adaptador en memoria para los tests y otro en disco.

## Proyecto 3: `taberna`, un chat con tokio

Un servidor de chat TCP donde varios clientes se conectan y ven los mensajes de los demás. Se puede probar con `nc localhost 7000` desde varias terminales.

Hitos:

1. Un servidor con `tokio::net::TcpListener` que acepta conexiones y responde un saludo.
2. Una tarea por cliente que lee líneas y las reenvía a todos con un canal `tokio::sync::broadcast` (zona 10).
3. Nombres: el primer mensaje de cada cliente es su nombre; los mensajes salen como `nombre: texto`.
4. Avisos de entrada y salida (`Ferris se ha unido`), y cierre limpio con `Ctrl+C` (`tokio::signal`).
5. Extra: comandos como `/lista` y `/privado nombre texto`; tests de integración que conectan clientes de verdad.

## Proyecto 4: tu propio crate

Publica una biblioteca pequeña pero cuidada. La idea importa menos que el acabado: un parser de un formato sencillo, una estructura de datos, utilidades para tu juego favorito.

La lista:

1. Una API idiomática (lecciones 4 y 5): `Debug` y los traits comunes, conversiones, nombres estándar.
2. Errores de biblioteca (lección 6) con un enum `#[non_exhaustive]`.
3. Documentación con ejemplos que se ejecutan como doc tests, y `#![warn(missing_docs)]`.
4. Tests, clippy sin avisos y un CI (por ejemplo, GitHub Actions) que lo compruebe todo en cada push.
5. Versión `0.1.0` publicada con `cargo publish`, siguiendo semver (zona 8) a partir de ahí.

## ¿Y después?

Algunos caminos, según lo que te guste:

- **Web y servicios**: axum, sqlx, serde, tracing.
- **Línea de comandos**: clap, ratatui para interfaces en la terminal.
- **Juegos**: Bevy, macroquad.
- **Sistemas y embebidos**: el libro *The Embedded Rust Book*, `no_std`.
- **Rendimiento a fondo**: *The Rust Performance Book*, rayon para paralelismo.
- **Unsafe a fondo**: *The Rustonomicon*.

Y lee código de otros: los crates populares de crates.io son una escuela gratuita. Abre el código de `anyhow`, `itertools` o `smallvec` y verás muchas de las ideas de esta cumbre en la práctica.

Cuando hayas terminado tu proyecto, marca esta misión como completada y sube a enfrentarte al último jefe.
