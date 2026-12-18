---
title: "Trait objects: dyn Trait"
summary: "Mezclar tipos distintos en una misma lista con Box<dyn Trait>."
zone: 6
order: 7
xp: 70
exercises: [dyn-quiz, dyn-fill, dyn-spells]
---

Con genéricos, `&[T]` es una lista de elementos **del mismo tipo**: todos magos, o todos pociones. Pero a veces quieres una lista mezclada: un grimorio con hechizos de tipos distintos, una escena con figuras diferentes. Para eso están los **trait objects**.

## El problema

```rust compile_fail=E0308
trait Spell {
    fn cast(&self) -> String;
}

struct Fireball;
struct Frost;

impl Spell for Fireball {
    fn cast(&self) -> String {
        String::from("¡Fuego!")
    }
}

impl Spell for Frost {
    fn cast(&self) -> String {
        String::from("¡Hielo!")
    }
}

fn main() {
    let book = vec![Fireball, Frost];
    for spell in &book {
        println!("{}", spell.cast());
    }
}
```

Un `Vec` guarda valores de un solo tipo, y `Fireball` y `Frost` son tipos distintos, aunque los dos implementen `Spell`.

## `Box<dyn Spell>`

`dyn Spell` significa "algún tipo que implementa `Spell`, ya se verá cuál al ejecutar". Como cada tipo ocupa un tamaño distinto en memoria, no se puede guardar tal cual en un `Vec`: se mete en un `Box`, que guarda el valor en el heap y deja en el vector solo un puntero, siempre del mismo tamaño. (Verás `Box` a fondo en el Río Funcional.)

```rust
trait Spell {
    fn cast(&self) -> String;
}

struct Fireball;

struct Frost {
    power: u32,
}

impl Spell for Fireball {
    fn cast(&self) -> String {
        String::from("¡Fuego!")
    }
}

impl Spell for Frost {
    fn cast(&self) -> String {
        format!("¡Hielo de poder {}!", self.power)
    }
}

fn main() {
    let book: Vec<Box<dyn Spell>> = vec![Box::new(Fireball), Box::new(Frost { power: 3 })];
    for spell in &book {
        println!("{}", spell.cast());
    }
}
```

Ahora el vector es de `Box<dyn Spell>`: todos sus elementos son del mismo tipo (una caja con un hechizo), aunque dentro haya tipos distintos. Al llamar a `cast()`, Rust mira en ese momento qué tipo hay en la caja y llama a su versión.

## `&dyn Trait`

No siempre hace falta una caja. Si solo vas a prestar el valor, `&dyn Trait` vale igual:

```rust
trait Spell {
    fn cast(&self) -> String;
}

struct Fireball;

impl Spell for Fireball {
    fn cast(&self) -> String {
        String::from("¡Fuego!")
    }
}

fn cast_twice(spell: &dyn Spell) {
    println!("{} {}", spell.cast(), spell.cast());
}

fn main() {
    cast_twice(&Fireball);
}
```

## Devolver tipos distintos

¿Recuerdas que una función con `-> impl Trait` tiene que devolver siempre el mismo tipo? Con `Box<dyn Trait>` cada rama puede devolver uno distinto:

```rust
trait Spell {
    fn cast(&self) -> String;
}

struct Fireball;
struct Frost;

impl Spell for Fireball {
    fn cast(&self) -> String {
        String::from("¡Fuego!")
    }
}

impl Spell for Frost {
    fn cast(&self) -> String {
        String::from("¡Hielo!")
    }
}

fn learn(word: &str) -> Box<dyn Spell> {
    if word == "fuego" {
        Box::new(Fireball)
    } else {
        Box::new(Frost)
    }
}

fn main() {
    println!("{}", learn("fuego").cast());
    println!("{}", learn("hielo").cast());
}
```

Ahora entiendes el `Box<dyn Error>` del Pantano: una caja con cualquier tipo que implemente el trait `Error`.

## ¿Genéricos o `dyn`?

- **Genéricos** (`T: Trait`, `impl Trait`): el compilador sabe el tipo exacto y genera código para cada uno. Lo más rápido. Pero una lista solo puede tener un tipo.
- **Trait objects** (`dyn Trait`): el tipo se decide al ejecutar, con un pequeño coste por llamada. A cambio, puedes mezclar tipos.

Usa genéricos por defecto y `dyn` cuando necesites mezclar.

## Misión

Una pregunta, dos huecos y un grimorio con hechizos de todo tipo.
