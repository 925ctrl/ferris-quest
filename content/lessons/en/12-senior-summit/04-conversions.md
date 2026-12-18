---
title: "Idiomatic APIs: conversions"
summary: "The traits that make your types fit with the rest of Rust: From, TryFrom, FromStr, AsRef, Display, and the names everyone expects."
zone: 12
order: 4
xp: 80
exercises: [conv-quiz, conv-fill, conv-rgb]
---

A good Rust API goes unnoticed: your types work with `?`, with `.parse()`, with `println!`, with `.into()`, just like the standard library's. You get there by implementing a few standard traits and following some naming conventions. This lesson is the list.

## The traits almost every type should have

If it makes sense for your type, derive or implement these, because users of your crate **cannot** add them later (because of the orphan rule):

- `Debug`: always. Without it, nobody can print your type in an `assert_eq!` or a `{:?}`.
- `Clone`, `Copy` (if it is small and holds no resources), `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`: depending on what your type means.
- `Default`: if there is a reasonable "empty" value.
- `Display`: if it has a natural way of being shown to a person.

## `From` and `Into`

`From<T>` says "a `T` can be turned into my type, always, without failing". By implementing it, you get `Into` for free in the opposite direction, and the `?` operator uses it to convert errors (you saw that in the swamp):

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

A very common trick: accepting `impl Into<String>` in constructors, so that both a `&str` and a `String` can be passed without the caller writing `.to_string()`:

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
    println!("{} and {}", a.name, b.name);
}
```

## `TryFrom`: conversions that can fail

When the conversion can fail, you use `TryFrom`, which returns a `Result`. Just like with `From`, implementing it gives you `try_into()`:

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
            Err(format!("{value} is not a level between 1 and 99"))
        }
    }
}

fn main() {
    if let Ok(level) = Level::try_from(42) {
        println!("level {}", level.0);
    }
    let bad: Result<Level, _> = 150u32.try_into();
    println!("{bad:?}");
}
```

## `FromStr` and `Display`: text there and back

`FromStr` is what makes `.parse()` work. `Display` is what `println!("{}")` and `.to_string()` use. Together they let you turn your type into text and back:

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
        let (x, y) = text.split_once(',').ok_or("missing comma")?;
        let x = x.trim().parse().map_err(|_| "x is not a number")?;
        let y = y.trim().parse().map_err(|_| "y is not a number")?;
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

Notice `.ok_or("missing comma")?`: the error's `&str` is turned into a `String` thanks to `From`, the same mechanism as before.

## `AsRef`: accepting several forms of the same thing

`AsRef<T>` means "I can be seen as a `&T` for free". File functions use it to accept `&str`, `String`, `Path` or `PathBuf`: `fn open<P: AsRef<Path>>(path: P)`. You can do the same:

```rust
fn shout<S: AsRef<str>>(text: S) -> String {
    text.as_ref().to_uppercase()
}

fn main() {
    println!("{} {}", shout("hello"), shout(String::from("bye")));
}
```

Use it sparingly: a normal `&str` already accepts a `&String` thanks to `Deref`. `AsRef` shines with paths and with generic functions.

## Names everyone expects

Rust programmers guess what a method does from its name. Respect the conventions:

| Prefix | Cost | Ownership | Example |
| --- | --- | --- | --- |
| `as_` | free | borrow → borrow | `str::as_bytes` |
| `to_` | may cost | borrow → new value | `str::to_uppercase` |
| `into_` | usually cheap | consumes `self` | `String::into_bytes` |

And others: `iter()`, `iter_mut()` and `into_iter()` for walking; `new` for the main constructor, `with_...` for variants (`Vec::with_capacity`); `is_...` and `has_...` for what returns `bool`; `try_...` for what returns `Result`. Getters do not use `get_`: it is `name()`, not `get_name()`.

## Mission

A question about names, a few gaps in a `TryFrom` and an `Rgb` type that converts from and to text and numbers.
