---
title: "Default methods"
summary: "Traits that come with ready-made code, and how to override it."
zone: 6
order: 4
xp: 60
exercises: [tdefault-quiz, tdefault-fill, tdefault-guards]
---

A trait does not have to be just signatures. It can bring methods **with a body**: the types that implement it get them for free, and can change them if they want.

## A method with a body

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
        String::from("Frog")
    }

    fn sound(&self) -> String {
        String::from("croak")
    }
}

impl Creature for Snail {
    fn name(&self) -> String {
        String::from("Snail")
    }
}

fn main() {
    println!("{}: {}", Frog.name(), Frog.sound()); // Frog: croak
    println!("{}: {}", Snail.name(), Snail.sound()); // Snail: ...
}
```

- `name` has no body: every type **must** write it.
- `sound` has a default body: `Snail` does not write it and uses `"..."`; `Frog` **overrides** it with its own version.

## Default methods that use the required ones

The most powerful part: a default method can call the trait's other methods, even though it does not yet know how each type will do them:

```rust
trait Creature {
    fn name(&self) -> String;

    fn sound(&self) -> String {
        String::from("...")
    }

    fn introduce(&self) -> String {
        format!("I am {} and I say {}", self.name(), self.sound())
    }
}

struct Frog;

impl Creature for Frog {
    fn name(&self) -> String {
        String::from("the frog")
    }

    fn sound(&self) -> String {
        String::from("croak")
    }
}

fn main() {
    println!("{}", Frog.introduce()); // I am the frog and I say croak
}
```

`Frog` only writes two methods and gets `introduce` ready-made. That way a trait can ask for little and give a lot. The standard library does this all the time: the `Iterator` trait only asks for one method, `next`, and in return gives dozens ready-made, such as `map`, `filter`, `sum` or `count`. You will see it in the Functional River.

## Mission

One question, one gap and the tower's guards.
