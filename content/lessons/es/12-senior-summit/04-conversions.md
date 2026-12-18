---
title: "APIs idiomáticas: conversiones"
summary: "Los traits que hacen que tus tipos encajen con el resto de Rust: From, TryFrom, FromStr, AsRef, Display, y los nombres que todos esperan."
zone: 12
order: 4
xp: 80
exercises: [conv-quiz, conv-fill, conv-rgb]
---

Una buena API de Rust no se nota: tus tipos funcionan con `?`, con `.parse()`, con `println!`, con `.into()`, igual que los de la biblioteca estándar. Eso se consigue implementando unos pocos traits estándar y siguiendo unas convenciones de nombres. Esta lección es la lista.

## Los traits que casi todo tipo debería tener

Si tiene sentido para tu tipo, deriva o implementa estos, porque quien use tu crate **no puede** añadirlos después (por la regla de los huérfanos):

- `Debug`: siempre. Sin él, nadie puede imprimir tu tipo en un `assert_eq!` ni en un `{:?}`.
- `Clone`, `Copy` (si es pequeño y sin recursos), `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`: según lo que signifique tu tipo.
- `Default`: si hay un valor "vacío" razonable.
- `Display`: si tiene una forma natural de mostrarse a una persona.

## `From` e `Into`

`From<T>` dice "un `T` se puede convertir en mi tipo, siempre, sin fallar". Al implementarlo, obtienes `Into` gratis en la dirección contraria, y el operador `?` lo usa para convertir errores (lo viste en el pantano):

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(f64);

impl From<f64> for Meters {
    fn from(value: f64) -> Meters {
        Meters(value)
    }
}

fn distance_to_tower(start: Meters) -> Meters {
    Meters(120.0 - start.0)
}

fn main() {
    let a = Meters::from(20.0);
    let b: Meters = 30.0.into();
    println!("{:?} {:?}", distance_to_tower(a), distance_to_tower(b));
}
```

Un truco muy común: aceptar `impl Into<String>` en constructores, para que se pueda pasar tanto un `&str` como un `String` sin que quien llama escriba `.to_string()`:

```rust
struct Hero {
    name: String,
}

impl Hero {
    fn new(name: impl Into<String>) -> Hero {
        Hero { name: name.into() }
    }
}

fn main() {
    let a = Hero::new("Ferris");
    let b = Hero::new(String::from("Corro"));
    println!("{} y {}", a.name, b.name);
}
```

## `TryFrom`: conversiones que pueden fallar

Cuando la conversión puede fallar, se usa `TryFrom`, que devuelve un `Result`. Igual que con `From`, implementarlo te da `try_into()`:

```rust
use std::convert::TryFrom;

#[derive(Debug)]
struct Level(u8);

impl TryFrom<u32> for Level {
    type Error = String;

    fn try_from(value: u32) -> Result<Level, String> {
        if (1..=99).contains(&value) {
            Ok(Level(value as u8))
        } else {
            Err(format!("{value} no es un nivel entre 1 y 99"))
        }
    }
}

fn main() {
    if let Ok(level) = Level::try_from(42) {
        println!("nivel {}", level.0);
    }
    let bad: Result<Level, _> = 150u32.try_into();
    println!("{bad:?}");
}
```

## `FromStr` y `Display`: texto de ida y vuelta

`FromStr` es lo que hace funcionar `.parse()`. `Display` es lo que usan `println!("{}")` y `.to_string()`. Juntos permiten convertir tu tipo en texto y de vuelta:

```rust
use std::fmt;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Coord {
    x: i32,
    y: i32,
}

impl FromStr for Coord {
    type Err = String;

    fn from_str(text: &str) -> Result<Coord, String> {
        let (x, y) = text.split_once(',').ok_or("falta la coma")?;
        let x = x.trim().parse().map_err(|_| "x no es un número")?;
        let y = y.trim().parse().map_err(|_| "y no es un número")?;
        Ok(Coord { x, y })
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

fn main() {
    let c: Coord = "3, -7".parse().unwrap();
    println!("{c}");
    assert_eq!(c.to_string().parse::<Coord>(), Ok(c));
    println!("{:?}", "3;7".parse::<Coord>());
}
```

Fíjate en `.ok_or("falta la coma")?`: el `&str` del error se convierte en `String` gracias a `From`, el mismo mecanismo de antes.

## `AsRef`: aceptar varias formas de lo mismo

`AsRef<T>` significa "me puedo ver como un `&T` gratis". Las funciones de archivos lo usan para aceptar `&str`, `String`, `Path` o `PathBuf`: `fn open<P: AsRef<Path>>(path: P)`. Tú puedes hacer lo mismo:

```rust
fn shout<S: AsRef<str>>(text: S) -> String {
    text.as_ref().to_uppercase()
}

fn main() {
    println!("{} {}", shout("hola"), shout(String::from("adiós")));
}
```

Úsalo con moderación: un `&str` normal ya acepta un `&String` gracias a `Deref`. `AsRef` brilla con rutas y con funciones genéricas.

## Nombres que todo el mundo espera

Los programadores de Rust adivinan qué hace un método por su nombre. Respeta las convenciones:

| Prefijo | Coste | Propiedad | Ejemplo |
| --- | --- | --- | --- |
| `as_` | gratis | préstamo → préstamo | `str::as_bytes` |
| `to_` | puede costar | préstamo → valor nuevo | `str::to_uppercase` |
| `into_` | normalmente barato | consume `self` | `String::into_bytes` |

Y otras: `iter()`, `iter_mut()` e `into_iter()` para recorrer; `new` para el constructor principal, `with_...` para variantes (`Vec::with_capacity`); `is_...` y `has_...` para lo que devuelve `bool`; `try_...` para lo que devuelve `Result`. Los getters no llevan `get_`: es `name()`, no `get_name()`.

## Misión

Una pregunta sobre nombres, unos huecos en un `TryFrom` y un tipo `Rgb` que se convierte de y a texto y números.
