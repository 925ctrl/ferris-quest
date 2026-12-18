---
title: "El trait Error y Box<dyn Error>"
summary: "Un tipo de error que acepta cualquier error."
zone: 5
order: 7
xp: 70
exercises: [dynerr-quiz, dynerr-fill, dynerr-pack]
---

Escribir un enum con `From` para cada error es lo correcto en una biblioteca que otros van a usar. Pero en un programa pequeño, o en `main`, a veces solo quieres decir "aquí puede fallar cualquier cosa; si falla, muestra el mensaje". Para eso Rust tiene `Box<dyn Error>`.

## El trait `Error`

La biblioteca estándar tiene un trait para "esto es un error": `std::error::Error`. Pide dos cosas que ya sabes dar: que el tipo tenga `Debug` y `Display`. Con eso, implementarlo es una línea vacía:

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct TooDeep(u32);

impl fmt::Display for TooDeep {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} metros es demasiado hondo", self.0)
    }
}

impl Error for TooDeep {}

fn main() {
    let e = TooDeep(250);
    println!("{e}");
}
```

Los errores de la biblioteca estándar, como `ParseIntError`, ya implementan `Error`.

## `Box<dyn Error>`: una caja para cualquier error

`Box<dyn Error>` se lee "una caja con algún error dentro, no importa de qué tipo". Verás `Box` y `dyn` a fondo en la Torre de los Traits y en el Río Funcional; de momento, úsalo como tipo de error comodín:

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct TooDeep(u32);

impl fmt::Display for TooDeep {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} metros es demasiado hondo", self.0)
    }
}

impl Error for TooDeep {}

fn read_depth(text: &str) -> Result<u32, Box<dyn Error>> {
    let depth: u32 = text.trim().parse()?;
    if depth == 0 {
        return Err("la profundidad no puede ser 0".into());
    }
    if depth > 100 {
        return Err(Box::new(TooDeep(depth)));
    }
    Ok(depth)
}

fn main() {
    for input in ["40", "hondo", "0", "250"] {
        match read_depth(input) {
            Ok(d) => println!("{d} metros"),
            Err(e) => println!("Error: {e}"),
        }
    }
}
```

Tres formas de meter un error en la caja:

- `?` con cualquier error que implemente `Error`: aquí, el `ParseIntError` de `parse`. `?` usa `From` para meterlo en la caja.
- `Box::new(tu_error)` con un error propio.
- `"texto".into()` o `format!(...).into()`: un texto suelto también vale como error. `into()` es el otro lado de `From`: convierte el valor en el tipo que se espera.

Todos se imprimen igual con `{}`, porque todos implementan `Display`.

## `main` con `Box<dyn Error>`

Es la forma típica de escribir `main` cuando puede fallar por motivos distintos:

```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let frogs: u32 = "7".parse()?;
    let weight: f64 = "2.5".parse()?;
    if frogs == 0 {
        return Err("no hay ranas".into());
    }
    println!("{} kg de ranas", frogs as f64 * weight);
    Ok(())
}
```

`"7".parse::<u32>()` falla con `ParseIntError` y `"2.5".parse::<f64>()` con `ParseFloatError`: tipos distintos, y la caja acepta los dos.

## ¿Enum propio o caja?

- **Enum propio**: quien llama puede hacer `match` y reaccionar a cada caso. Ideal en bibliotecas y en código que necesita decidir.
- **`Box<dyn Error>`**: rápido de escribir, acepta todo, pero quien llama solo puede mostrar el mensaje. Ideal en `main`, scripts y prototipos.

## Misión

Una pregunta, dos huecos y la mochila del explorador.
