---
title: "Traits as parameters"
summary: "impl Trait, T: Trait, several bounds, where and returning impl Trait."
zone: 6
order: 5
xp: 70
exercises: [bound-quiz, bound-fill, bound-loads]
---

You already know how to define traits and implement them. Now comes the useful part: writing functions that accept **any type that implements a trait**. You bring together the first two floors: generics with trait bounds, but with your own traits.

## `impl Trait` in a parameter

```rust
trait Describe {
    fn describe(&self) -> String;
}

struct Wizard {
    name: String,
}

struct Potion {
    color: String,
}

impl Describe for Wizard {
    fn describe(&self) -> String {
        format!("the wizard {}", self.name)
    }
}

impl Describe for Potion {
    fn describe(&self) -> String {
        format!("a {} potion", self.color)
    }
}

fn announce(item: &impl Describe) {
    println!("Attention! Here comes {}", item.describe());
}

fn main() {
    announce(&Wizard { name: String::from("Merlin") });
    announce(&Potion { color: String::from("red") });
}
```

`item: &impl Describe` reads "a reference to something, of any type, that implements `Describe`". Inside the function you can only use what the trait promises: `describe()`. You do not know whether it is a wizard or a potion, and you do not need to.

## The long form: `<T: Trait>`

`impl Trait` is a shortcut. The full form is a generic with a bound, as in the first lesson:

```rust
trait Describe {
    fn describe(&self) -> String;
}

impl Describe for u32 {
    fn describe(&self) -> String {
        format!("{self} coins")
    }
}

fn announce<T: Describe>(item: &T) {
    println!("Attention! Here comes {}", item.describe());
}

fn announce_all<T: Describe>(items: &[T]) {
    for item in items {
        announce(item);
    }
}

fn main() {
    announce_all(&[5, 10]);
}
```

When to use each? With `impl Trait`, each parameter can have a different type. With `T`, everything that uses `T` must have the **same** type. And in `&[T]` you need `T`: it is a slice of elements that are all alike.

## Several bounds: `+` and `where`

If you need the type to be able to do several things, add them with `+`:

```rust
use std::fmt::Display;

fn show_bigger<T: PartialOrd + Display>(a: T, b: T) {
    if a >= b {
        println!("{a} wins");
    } else {
        println!("{b} wins");
    }
}

fn main() {
    show_bigger(3, 8);
    show_bigger("frog", "heron");
}
```

When the signature gets long, `where` moves the conditions to their own line. It means exactly the same:

```rust
use std::fmt::{Debug, Display};

fn report<T, U>(label: T, value: U) -> String
where
    T: Display,
    U: Debug + Clone,
{
    format!("{label}: {:?}", value.clone())
}

fn main() {
    println!("{}", report("potions", vec![1, 2]));
}
```

## Returning `impl Trait`

You can also return "something that implements a trait" without saying the exact type:

```rust
trait Describe {
    fn describe(&self) -> String;
}

struct Lantern {
    hours: u32,
}

impl Describe for Lantern {
    fn describe(&self) -> String {
        format!("a lantern for {} hours", self.hours)
    }
}

fn starter_gear() -> impl Describe {
    Lantern { hours: 8 }
}

fn main() {
    println!("{}", starter_gear().describe());
}
```

The caller only knows it can use `describe()`. Careful: the function must always return the **same** type; it cannot return a `Lantern` in an `if` and a `Potion` in the `else`. That takes trait objects, two floors up.

## Mission

One question, one gap and the scale for the tower's loads.
