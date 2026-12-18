---
title: "Métodos de Result"
summary: "unwrap_or, map, map_err, ok y ok_or: tratar errores sin match."
zone: 5
order: 2
xp: 60
exercises: [rmethods-quiz, rmethods-fill, rmethods-depth]
---

Con `match` puedes tratar cualquier `Result`, pero escribir un `match` entero para cada cosa pequeña cansa. `Result` (y `Option`) traen métodos para los casos más comunes. Ya conoces `unwrap_or`; aquí van sus compañeros.

## Un valor por defecto: `unwrap_or`

Da lo de dentro de `Ok`, o el valor que le pases si hay un `Err`:

```rust
fn main() {
    let good: u32 = "15".parse().unwrap_or(0);
    let bad: u32 = "quince".parse().unwrap_or(0);
    println!("{good} {bad}"); // 15 0
}
```

## Preguntar sin abrir: `is_ok` y `is_err`

A veces solo quieres saber si salió bien:

```rust
fn main() {
    let input = "3a";
    if input.parse::<u32>().is_err() {
        println!("'{input}' no es un número");
    }
}
```

## Transformar el éxito: `map`

`map` aplica una closure al valor de `Ok` y deja el `Err` tal cual. Así trabajas con el valor "como si" todo fuera bien, sin perder el error:

```rust
fn main() {
    let doubled = "7".parse::<u32>().map(|n| n * 2);
    println!("{doubled:?}"); // Ok(14)

    let broken = "siete".parse::<u32>().map(|n| n * 2);
    println!("{broken:?}"); // Err(ParseIntError { kind: InvalidDigit })
}
```

## Transformar el error: `map_err`

`map_err` es el espejo de `map`: cambia el `Err` y deja el `Ok`. Sirve para convertir un error técnico en uno que tenga sentido para tu programa:

```rust
fn parse_depth(text: &str) -> Result<u32, String> {
    text.parse::<u32>().map_err(|e| format!("'{text}' no es una profundidad: {e}"))
}

fn main() {
    println!("{:?}", parse_depth("8"));
    println!("{:?}", parse_depth("hondo"));
}
```

Imprime `Ok(8)` y `Err("'hondo' no es una profundidad: invalid digit found in string")`. El error de `parse` (un `ParseIntError`) se puede meter en un texto con `{e}`.

## Entre `Option` y `Result`

- `ok()` convierte un `Result` en `Option`: `Ok(v)` pasa a `Some(v)` y el error se tira.
- `ok_or(error)` hace lo contrario: `Some(v)` pasa a `Ok(v)` y `None` pasa a `Err(error)`.

```rust
fn main() {
    let maybe: Option<u32> = "12".parse().ok();
    println!("{maybe:?}"); // Some(12)

    let lanterns = ["rojo", "azul"];
    let found = lanterns.iter().position(|&l| l == "verde").ok_or("no hay farol verde");
    println!("{found:?}"); // Err("no hay farol verde")
}
```

`ok_or` es muy útil cuando una búsqueda devuelve `Option` pero tu función devuelve `Result`: el `None` no dice por qué, y con `ok_or` le pones la explicación.

## Misión

Una pregunta, dos huecos y un lector de profundidades del pantano.
