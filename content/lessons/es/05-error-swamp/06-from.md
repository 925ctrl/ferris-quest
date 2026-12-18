---
title: "Convertir errores con From"
summary: "Cómo ? convierte un error en otro, y cómo enseñárselo."
zone: 5
order: 6
xp: 70
exercises: [from-quiz, from-fill, from-recipe]
---

En el pantano vive una bruja que apunta sus pociones así: `"ojo de sapo: 3"`. Leer una línea puede fallar de dos maneras: que falten los dos puntos (un error tuyo) o que la cantidad no sea un número (un `ParseIntError` de `parse`). Tu función solo puede devolver **un** tipo de error. ¿Cómo encajan los dos?

## El problema

Si tu error es un enum propio, `?` no sabe meter un `ParseIntError` en él:

```rust compile_fail=E0277
#[derive(Debug)]
enum RecipeError {
    MissingColon,
    BadAmount,
}

fn parse_ingredient(line: &str) -> Result<u32, RecipeError> {
    let (_, amount) = line.split_once(':').ok_or(RecipeError::MissingColon)?;
    let amount = amount.trim().parse::<u32>()?;
    Ok(amount)
}

fn main() {
    println!("{:?}", parse_ingredient("ojo de sapo: 3"));
    println!("{:?}", RecipeError::BadAmount);
}
```

El compilador dice que `?` no puede convertir el error a `RecipeError`. Podrías poner `map_err` en cada `parse`, pero hay una forma mejor.

## Lo que `?` hace de verdad

Hasta ahora te contamos que `?` hace `Err(e) => return Err(e)`. En realidad hace un pasito más:

```text
Err(e) => return Err(From::from(e))
```

`From` es el trait de las conversiones: `From::from(e)` convierte `e` en el tipo de error de la función. Ya lo usas desde la primera zona: `String::from("hola")` convierte un `&str` en `String`. Si le enseñas a tu error a construirse **desde** un `ParseIntError`, `?` lo usará solo.

## Implementar `From`

```rust
use std::num::ParseIntError;

#[derive(Debug)]
enum RecipeError {
    MissingColon,
    BadAmount(ParseIntError),
}

impl From<ParseIntError> for RecipeError {
    fn from(e: ParseIntError) -> Self {
        RecipeError::BadAmount(e)
    }
}

fn parse_ingredient(line: &str) -> Result<(String, u32), RecipeError> {
    let (name, amount) = line.split_once(':').ok_or(RecipeError::MissingColon)?;
    let amount: u32 = amount.trim().parse()?;
    Ok((name.trim().to_string(), amount))
}

fn main() {
    for line in ["ojo de sapo: 3", "baba de caracol", "hongo: muchos"] {
        match parse_ingredient(line) {
            Ok((name, amount)) => println!("{amount} x {name}"),
            Err(RecipeError::MissingColon) => println!("falta ':' en '{line}'"),
            Err(RecipeError::BadAmount(e)) => println!("cantidad mala en '{line}': {e}"),
        }
    }
}
```

- `impl From<ParseIntError> for RecipeError` se lee "así se crea un `RecipeError` a partir de un `ParseIntError`".
- `from` recibe el error original y devuelve `Self`, que aquí es `RecipeError`.
- El caso `BadAmount` guarda el `ParseIntError` dentro, así no se pierde la información.

Ahora el `?` detrás de `parse()` funciona: ve un `ParseIntError`, llama a `RecipeError::from` y devuelve el resultado.

## Dos caminos para el mismo fin

Para cada error que no es tuyo puedes elegir:

- `map_err(...)` en el sitio: bueno si solo pasa una vez, o si cada sitio necesita un error distinto.
- `impl From`: bueno si el mismo tipo de error aparece en muchos sitios. Lo escribes una vez y todos los `?` lo usan.

Las dos cosas se pueden mezclar en la misma función, como arriba: `ok_or` para el caso propio y `From` para el de `parse`.

## Misión

Una pregunta, dos huecos y el recetario de la bruja.
