---
title: "El operador ?"
summary: "Pasar el error hacia arriba con un solo carácter."
zone: 5
order: 3
xp: 70
exercises: [question-quiz, question-order, question-total]
---

Muchas veces una función no sabe qué hacer con un error y lo mejor es **devolverlo** a quien la llamó. Con `match` se hace así:

```rust
use std::num::ParseIntError;

fn total(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let x = match a.parse::<u32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    let y = match b.parse::<u32>() {
        Ok(n) => n,
        Err(e) => return Err(e),
    };
    Ok(x + y)
}

fn main() {
    println!("{:?}", total("2", "3")); // Ok(5)
    println!("{:?}", total("2", "tres")); // Err(ParseIntError { kind: InvalidDigit })
}
```

`ParseIntError` es el tipo de error que devuelve `parse` cuando lee números enteros. Vive en `std::num`, de ahí el `use`.

Los dos `match` dicen lo mismo: "si es `Ok`, dame el valor; si es `Err`, sal de la función devolviendo ese error". Es tan habitual que Rust tiene un operador solo para eso.

## `?`

Pon `?` detrás de un `Result` y hace exactamente ese `match`:

```rust
use std::num::ParseIntError;

fn total(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let x: u32 = a.parse()?;
    let y: u32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", total("2", "3")); // Ok(5)
    println!("{:?}", total("2", "tres")); // Err(ParseIntError { kind: InvalidDigit })
}
```

- Si es `Ok(valor)`, la expresión vale `valor` y la función sigue.
- Si es `Err(e)`, la función termina en ese mismo punto y devuelve `Err(e)`.

Fíjate en que el final sigue siendo `Ok(x + y)`: `?` saca los valores, pero la función tiene que devolver un `Result`.

Se puede encadenar dentro de expresiones:

```rust
use std::num::ParseIntError;

fn total(a: &str, b: &str) -> Result<u32, ParseIntError> {
    Ok(a.trim().parse::<u32>()? + b.trim().parse::<u32>()?)
}

fn main() {
    println!("{:?}", total(" 4", "5 ")); // Ok(9)
}
```

## En un bucle

`?` también funciona dentro de un `for`: al primer error, la función entera se para.

```rust
use std::num::ParseIntError;

fn total_all(items: &[&str]) -> Result<u32, ParseIntError> {
    let mut sum = 0;
    for item in items {
        sum += item.parse::<u32>()?;
    }
    Ok(sum)
}

fn main() {
    println!("{:?}", total_all(&["1", "2", "3"])); // Ok(6)
    println!("{:?}", total_all(&["1", "x", "3"])); // Err(...)
}
```

## Solo donde se puede devolver un error

`?` necesita poder salir de la función con un `Err`. Si la función no devuelve `Result`, no compila:

```rust compile_fail=E0277
fn main() {
    let n: u32 = "5".parse()?;
    println!("{n}");
}
```

El compilador explica que `?` solo se puede usar en una función que devuelve `Result` u `Option`. Aquí `main` no devuelve nada. En la próxima lección verás cómo arreglarlo.

Además, el error que sale con `?` tiene que encajar en el tipo de error de la función. Con un solo tipo de error, como aquí, no hay problema; mezclar varios tipos lo resolverás más adelante en el pantano.

## Misión

Una pregunta, unas líneas desordenadas y un sumador que no se traga los errores.
