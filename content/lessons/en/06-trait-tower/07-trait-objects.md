---
title: "Trait objects: dyn Trait"
summary: "Mixing different types in the same list with Box<dyn Trait>."
zone: 6
order: 7
xp: 70
exercises: [dyn-quiz, dyn-fill, dyn-spells]
---

With generics, `&[T]` is a list of elements **of the same type**: all wizards, or all potions. But sometimes you want a mixed list: a spellbook with spells of different types, a scene with different shapes. That is what **trait objects** are for.

## The problem

```rust compile_fail=E0308
trait Spell {
    fn cast(&self) -> String;
}

struct Fireball;
struct Frost;

impl Spell for Fireball {
    fn cast(&self) -> String {
        String::from("Fire!")
    }
}

impl Spell for Frost {
    fn cast(&self) -> String {
        String::from("Ice!")
    }
}

fn main() {
    let book = vec![Fireball, Frost];
    for spell in &book {
        println!("{}", spell.cast());
    }
}
```

A `Vec` stores values of a single type, and `Fireball` and `Frost` are different types, even though both implement `Spell`.

## `Box<dyn Spell>`

`dyn Spell` means "some type that implements `Spell`, we will see which one at run time". Since each type takes up a different amount of memory, it cannot be stored as is in a `Vec`: it goes into a `Box`, which keeps the value on the heap and leaves only a pointer in the vector, always the same size. (You will see `Box` in depth in the Functional River.)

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
        String::from("Fire!")
    }
}

impl Spell for Frost {
    fn cast(&self) -> String {
        format!("Ice of power {}!", self.power)
    }
}

fn main() {
    let book: Vec<Box<dyn Spell>> = vec![Box::new(Fireball), Box::new(Frost { power: 3 })];
    for spell in &book {
        println!("{}", spell.cast());
    }
}
```

Now the vector holds `Box<dyn Spell>`: all its elements have the same type (a box with a spell), even though there are different types inside. When calling `cast()`, Rust looks at that moment at which type is in the box and calls its version.

## `&dyn Trait`

You do not always need a box. If you are only going to lend the value, `&dyn Trait` works just as well:

```rust
trait Spell {
    fn cast(&self) -> String;
}

struct Fireball;

impl Spell for Fireball {
    fn cast(&self) -> String {
        String::from("Fire!")
    }
}

fn cast_twice(spell: &dyn Spell) {
    println!("{} {}", spell.cast(), spell.cast());
}

fn main() {
    cast_twice(&Fireball);
}
```

## Returning different types

Remember that a function with `-> impl Trait` must always return the same type? With `Box<dyn Trait>` each branch can return a different one:

```rust
trait Spell {
    fn cast(&self) -> String;
}

struct Fireball;
struct Frost;

impl Spell for Fireball {
    fn cast(&self) -> String {
        String::from("Fire!")
    }
}

impl Spell for Frost {
    fn cast(&self) -> String {
        String::from("Ice!")
    }
}

fn learn(word: &str) -> Box<dyn Spell> {
    if word == "fire" {
        Box::new(Fireball)
    } else {
        Box::new(Frost)
    }
}

fn main() {
    println!("{}", learn("fire").cast());
    println!("{}", learn("ice").cast());
}
```

Now you understand the `Box<dyn Error>` from the Swamp: a box with any type that implements the `Error` trait.

## Generics or `dyn`?

- **Generics** (`T: Trait`, `impl Trait`): the compiler knows the exact type and generates code for each one. The fastest. But a list can only hold one type.
- **Trait objects** (`dyn Trait`): the type is decided at run time, with a small cost per call. In return, you can mix types.

Use generics by default and `dyn` when you need to mix.

## Mission

One question, two gaps and a spellbook with spells of every kind.
