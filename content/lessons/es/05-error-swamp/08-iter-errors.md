---
title: "Errores en iteradores"
summary: "collect a Result, filter_map y contar fallos."
zone: 5
order: 8
xp: 70
exercises: [itererr-quiz, itererr-order, itererr-readings]
---

En el pantano hay sensores que apuntan la profundidad cada hora en una línea de texto: `"4 8 15 16"`. Leerlos con `map` y `parse` da un iterador de `Result`: uno por cada número. ¿Qué haces con ellos? Depende de lo que necesites.

## Todo o nada: `collect` en un `Result`

Si **un solo** valor malo invalida toda la lista, colecciona en un `Result<Vec<_>, _>`:

```rust
use std::num::ParseIntError;

fn main() {
    let good: Result<Vec<u32>, ParseIntError> = "4 8 15"
        .split_whitespace()
        .map(|w| w.parse::<u32>())
        .collect();
    println!("{good:?}"); // Ok([4, 8, 15])

    let bad: Result<Vec<u32>, ParseIntError> = "4 ocho 15"
        .split_whitespace()
        .map(|w| w.parse::<u32>())
        .collect();
    println!("{bad:?}"); // Err(ParseIntError { kind: InvalidDigit })
}
```

`collect` es listo: si le pides un `Result<Vec<T>, E>`, va metiendo los `Ok` en el vector y, al primer `Err`, para y devuelve ese error. Así encaja perfecto con `?`:

```rust
use std::num::ParseIntError;

fn deepest(text: &str) -> Result<u32, ParseIntError> {
    let depths = text
        .split_whitespace()
        .map(|w| w.parse::<u32>())
        .collect::<Result<Vec<u32>, _>>()?;
    Ok(depths.into_iter().max().unwrap_or(0))
}

fn main() {
    println!("{:?}", deepest("4 8 15 16")); // Ok(16)
    println!("{:?}", deepest("4 ?? 15")); // Err(...)
}
```

`collect::<Tipo>()` es otra forma de decirle a `collect` qué construir, sin anotar la variable. Esos `::<>` se llaman *turbofish*. El `_` deja que Rust deduzca el tipo del error.

## Quedarse con los buenos: `filter_map`

Si los valores malos simplemente se ignoran, usa `filter_map`. Su closure devuelve un `Option`: los `Some` pasan (ya desenvueltos) y los `None` se descartan. Con `ok()` conviertes cada `Result` en `Option`:

```rust
fn main() {
    let readings: Vec<u32> = "4 ?? 15 roto 16"
        .split_whitespace()
        .filter_map(|w| w.parse().ok())
        .collect();
    println!("{readings:?}"); // [4, 15, 16]
}
```

Es como un `filter` y un `map` a la vez.

## Contar los fallos

A veces quieres saber cuántos fallaron, por ejemplo para avisar de un sensor roto:

```rust
fn main() {
    let broken = "4 ?? 15 roto 16"
        .split_whitespace()
        .filter(|w| w.parse::<u32>().is_err())
        .count();
    println!("{broken} lecturas rotas"); // 2 lecturas rotas
}
```

## Cuál elegir

- `collect::<Result<Vec<_>, _>>()`: los datos tienen que estar perfectos. Un fallo, todo falla.
- `filter_map(|x| x.parse().ok())`: los fallos se ignoran en silencio.
- `filter(... is_err()).count()`: quieres saber cuántos fallaron.

Ignorar errores en silencio es cómodo, pero peligroso: si lo haces, que sea a propósito.

## Misión

Una pregunta, unas líneas desordenadas y el lector de los sensores.
