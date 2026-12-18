---
title: "Métodos por defecto"
summary: "Traits que traen código hecho, y cómo sobrescribirlo."
zone: 6
order: 4
xp: 60
exercises: [tdefault-quiz, tdefault-fill, tdefault-guards]
---

Un trait no tiene por qué ser solo firmas. Puede traer métodos **con cuerpo**: los tipos que lo implementen los reciben gratis, y pueden cambiarlos si quieren.

## Un método con cuerpo

```rust
trait Creature {
    fn name(&self) -> String;

    fn sound(&self) -> String {
        String::from("...")
    }
}

struct Frog;
struct Snail;

impl Creature for Frog {
    fn name(&self) -> String {
        String::from("Rana")
    }

    fn sound(&self) -> String {
        String::from("croac")
    }
}

impl Creature for Snail {
    fn name(&self) -> String {
        String::from("Caracol")
    }
}

fn main() {
    println!("{}: {}", Frog.name(), Frog.sound()); // Rana: croac
    println!("{}: {}", Snail.name(), Snail.sound()); // Caracol: ...
}
```

- `name` no tiene cuerpo: cada tipo **debe** escribirlo.
- `sound` tiene un cuerpo por defecto: `Snail` no lo escribe y usa `"..."`; `Frog` lo **sobrescribe** con su propia versión.

## Métodos por defecto que usan a los obligatorios

Lo más potente: un método por defecto puede llamar a los demás métodos del trait, aunque todavía no sepa cómo los hará cada tipo:

```rust
trait Creature {
    fn name(&self) -> String;

    fn sound(&self) -> String {
        String::from("...")
    }

    fn introduce(&self) -> String {
        format!("Soy {} y digo {}", self.name(), self.sound())
    }
}

struct Frog;

impl Creature for Frog {
    fn name(&self) -> String {
        String::from("la rana")
    }

    fn sound(&self) -> String {
        String::from("croac")
    }
}

fn main() {
    println!("{}", Frog.introduce()); // Soy la rana y digo croac
}
```

`Frog` solo escribe dos métodos y recibe `introduce` hecho. Así un trait puede pedir poco y dar mucho. La biblioteca estándar lo usa todo el rato: el trait `Iterator` solo pide un método, `next`, y a cambio da docenas hechas, como `map`, `filter`, `sum` o `count`. Lo verás en el Río Funcional.

## Misión

Una pregunta, un hueco y los guardianes de la torre.
