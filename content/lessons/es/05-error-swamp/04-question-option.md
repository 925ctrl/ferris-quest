---
title: "? con Option y en main"
summary: "El mismo atajo para valores que faltan, y un main que puede fallar."
zone: 5
order: 4
xp: 60
exercises: [qopt-quiz, qopt-fill, qopt-grid]
---

`?` no es solo para `Result`. También funciona con `Option`, dentro de una función que devuelve `Option`:

- Si es `Some(valor)`, la expresión vale `valor` y la función sigue.
- Si es `None`, la función termina y devuelve `None`.

## Cadenas de cosas que pueden faltar

Quieres la inicial de la primera palabra de un texto, en mayúscula. Puede que no haya palabras, y puede que... bueno, con `?` no tienes que pensar en cada caso:

```rust
fn first_initial(text: &str) -> Option<char> {
    let word = text.split_whitespace().next()?;
    let c = word.chars().next()?;
    Some(c.to_ascii_uppercase())
}

fn main() {
    println!("{:?}", first_initial("  pantano oscuro")); // Some('P')
    println!("{:?}", first_initial("   ")); // None
}
```

`to_ascii_uppercase()` pasa una letra sin tilde a mayúscula. Si `split_whitespace().next()` da `None`, la función devuelve `None` en esa misma línea.

Otro ejemplo clásico: leer una casilla de un mapa guardado como `Vec` de filas. `get` devuelve `Option`, así que `?` encaja perfecto:

```rust
fn cell(grid: &[Vec<u32>], row: usize, col: usize) -> Option<u32> {
    let line = grid.get(row)?;
    line.get(col).copied()
}

fn main() {
    let swamp = vec![vec![1, 2, 3], vec![4, 5, 6]];
    println!("{:?}", cell(&swamp, 1, 2)); // Some(6)
    println!("{:?}", cell(&swamp, 5, 0)); // None
}
```

## No se mezclan

En una función que devuelve `Option`, `?` solo vale con `Option`; en una que devuelve `Result`, solo con `Result`:

```rust compile_fail=E0277
fn parse_first(text: &str) -> Option<u32> {
    let word = text.split_whitespace().next()?;
    let n: u32 = word.parse()?;
    Some(n)
}

fn main() {
    println!("{:?}", parse_first("7 ranas"));
}
```

`parse` devuelve un `Result` y la función devuelve `Option`: ¿qué haría `?` con el error? Para cruzar de un lado a otro usa lo que viste dos lecciones atrás: `.ok()?` convierte el `Result` en `Option` antes del `?`:

```rust
fn parse_first(text: &str) -> Option<u32> {
    let word = text.split_whitespace().next()?;
    let n: u32 = word.parse().ok()?;
    Some(n)
}

fn main() {
    println!("{:?}", parse_first("7 ranas")); // Some(7)
    println!("{:?}", parse_first("siete ranas")); // None
}
```

En sentido contrario, en una función que devuelve `Result`, usa `.ok_or(error)?` sobre un `Option`.

## Un `main` que devuelve `Result`

Antes viste que `?` no compila en un `main` normal. Pero `main` también puede devolver un `Result`:

```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let frogs: u32 = "7".parse()?;
    let flies: u32 = "21".parse()?;
    println!("Cada rana come {} moscas", flies / frogs);
    Ok(())
}
```

- `()` (se lee "unit") es el tipo de "nada": cuando todo va bien, `main` no tiene nada que devolver, así que termina con `Ok(())`.
- Si algún `?` encuentra un error, `main` termina, Rust imprime `Error: ` seguido del error, y el programa acaba con un código de fallo.

Es una forma cómoda de escribir programas pequeños sin llenar `main` de `match`.

## Misión

Una pregunta, tres huecos y un explorador de mapas que no se sale del borde.
