---
title: "Traits"
summary: "Defining shared behavior and implementing it for your types."
zone: 6
order: 3
xp: 70
exercises: [trait-quiz, trait-order, trait-shapes]
---

You have been hearing the word for several lessons: `Display`, `PartialOrd`, `From`. You have reached the floor of the tower where a **trait** is explained.

A trait is a named list of methods. A type **implements** the trait when it gives its own version of those methods. It is a way of saying "these different types can do the same thing", each in its own way.

## Defining a trait

```rust
pub trait Describe {
    fn describe(&self) -> String;
}
```

Only the method's signature is written, ending in `;`, with no body. It is a contract: any type that implements `Describe` will have a `describe` method that takes `&self` and returns a `String`.

## Implementing it

With `impl TraitName for Type` you give the body of each method for that type:

```rust
trait Describe {
    fn describe(&self) -> String;
}

struct Wizard {
    name: String,
    level: u32,
}

struct Potion {
    color: String,
}

impl Describe for Wizard {
    fn describe(&self) -> String {
        format!("{}, level {} wizard", self.name, self.level)
    }
}

impl Describe for Potion {
    fn describe(&self) -> String {
        format!("a {} potion", self.color)
    }
}

fn main() {
    let w = Wizard { name: String::from("Morgana"), level: 7 };
    let p = Potion { color: String::from("green") };
    println!("{}", w.describe());
    println!("{}", p.describe());
}
```

Both types have `describe`, but each does it its own way. To use the method you call it like any other: `w.describe()`.

## The whole contract must be met

If you forget a method, the compiler notices:

```rust compile_fail=E0046
trait Spell {
    fn name(&self) -> String;
    fn cost(&self) -> u32;
}

struct Fireball;

impl Spell for Fireball {
    fn name(&self) -> String {
        String::from("Fireball")
    }
}

fn main() {
    println!("{}", Fireball.name());
}
```

The error says `cost` is missing from the `impl`. `struct Fireball;` is a struct with no fields: handy when you only care about its methods.

## Also for types that are not yours

You can implement your trait for types from the standard library:

```rust
trait Describe {
    fn describe(&self) -> String;
}

impl Describe for u32 {
    fn describe(&self) -> String {
        format!("{self} coins")
    }
}

fn main() {
    println!("{}", 50.describe()); // 50 coins
}
```

The rule is: you can implement **your** trait for any type, or any trait for **your** type. What you cannot do is implement someone else's trait for someone else's type (for example, `Display` for `Vec`), so that two libraries do not clash by defining the same thing.

## Mission

One question, some shuffled lines and three shapes that know how to work out their area.
