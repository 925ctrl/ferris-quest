---
title: "Errores propios"
summary: "Un enum de error con datos y un mensaje legible con Display."
zone: 5
order: 5
xp: 70
exercises: [cerr-quiz, cerr-fill, cerr-bridge]
---

En la Granja de Structs viste que un error como enum es mejor que un `String`: quien llama puede **decidir** qué hacer según el caso. Ahora vas a hacer errores completos, con datos dentro y un mensaje legible para personas.

## Un enum con un caso por fallo

Para leer la profundidad del pantano pueden pasar tres cosas malas: que no escriban nada, que no sea un número o que sea demasiado hondo. Cada una es un caso, y cada caso guarda lo que hace falta para explicarlo:

```rust
#[derive(Debug, PartialEq)]
enum DepthError {
    Empty,
    NotANumber(String),
    TooDeep(u32),
}

fn parse_depth(text: &str) -> Result<u32, DepthError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(DepthError::Empty);
    }
    let depth: u32 = text
        .parse()
        .map_err(|_| DepthError::NotANumber(text.to_string()))?;
    if depth > 100 {
        return Err(DepthError::TooDeep(depth));
    }
    Ok(depth)
}

fn main() {
    for input in ["40", "", "hondo", "250"] {
        match parse_depth(input) {
            Ok(d) => println!("{d} metros"),
            Err(DepthError::Empty) => println!("no escribiste nada"),
            Err(DepthError::NotANumber(t)) => println!("'{t}' no es un número"),
            Err(DepthError::TooDeep(d)) => println!("{d} es demasiado hondo"),
        }
    }
}
```

Fíjate en el `map_err(...)?`: `map_err` convierte el `ParseIntError` en tu `DepthError`, y `?` lo devuelve si hace falta. Es la combinación más común con errores propios.

## Un mensaje para personas: `Display`

`{:?}` (Debug) muestra el error como lo ve un programador: `NotANumber("hondo")`. Para un mensaje que pueda leer cualquiera, el tipo tiene que saber imprimirse con `{}`. Eso se consigue implementando `Display`:

```rust
use std::fmt;

#[derive(Debug)]
enum DepthError {
    Empty,
    NotANumber(String),
    TooDeep(u32),
}

impl fmt::Display for DepthError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DepthError::Empty => write!(f, "no escribiste ninguna profundidad"),
            DepthError::NotANumber(text) => write!(f, "'{text}' no es un número"),
            DepthError::TooDeep(d) => write!(f, "{d} metros es demasiado hondo"),
        }
    }
}

fn main() {
    let errors = [
        DepthError::Empty,
        DepthError::NotANumber("hondo".to_string()),
        DepthError::TooDeep(250),
    ];
    for e in errors {
        println!("Error: {e}");
    }
}
```

`Display` es un **trait**: una lista de métodos que un tipo promete tener. Los estudiarás a fondo en la Torre de los Traits; de momento, quédate con la receta:

- `impl fmt::Display for TuTipo { ... }` dice "así se imprime `TuTipo` con `{}`".
- Dentro va siempre el método `fmt` con esa firma exacta.
- `write!(f, ...)` funciona como `format!`, pero escribe en `f`, el destino del texto.

Una vez implementado, también tienes `to_string()` gratis:

```rust
use std::fmt;

#[derive(Debug)]
struct Leak(u32);

impl fmt::Display for Leak {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "la barca pierde {} litros", self.0)
    }
}

fn main() {
    let message = Leak(3).to_string();
    println!("{message}"); // la barca pierde 3 litros
}
```

Un buen error propio tiene las dos cosas: `Debug` para programadores (con `derive`) y `Display` para personas (escrito a mano).

## Misión

Una pregunta, dos huecos y el guardián del puente colgante.
