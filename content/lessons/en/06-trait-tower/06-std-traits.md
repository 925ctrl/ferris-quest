---
title: "Standard library traits"
summary: "derive, Display, Default and adding your types with Add."
zone: 6
order: 6
xp: 70
exercises: [std-quiz, std-fill, std-gold]
---

Now that you know what a trait is, many things you did "just because" make sense. `#[derive(Debug)]`, `impl fmt::Display`, `sort()` or using something as a `HashMap` key: they are all traits.

## `derive`: automatic implementations

`#[derive(...)]` asks the compiler to write the implementation of some traits for you. These are the most common:

- `Debug`: print with `{:?}`.
- `Clone`: copy with `.clone()`.
- `Copy`: copy on assignment, like numbers. It needs `Clone`, and only works if every field is `Copy` (a `String` is not).
- `PartialEq` and `Eq`: compare with `==`.
- `PartialOrd` and `Ord`: compare with `<` and `>`, and sort with `sort()`.
- `Hash`: be usable as a `HashMap` key (together with `Eq`).
- `Default`: an "empty" value with `::default()`.

```rust
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Rank {
    Apprentice,
    Mage,
    Archmage,
}

fn main() {
    let mut ranks = vec![Rank::Archmage, Rank::Apprentice, Rank::Mage, Rank::Mage];
    ranks.sort();
    println!("{ranks:?}"); // [Apprentice, Mage, Mage, Archmage]

    let first = ranks[0]; // Copy: ranks stays intact
    println!("{}", first == Rank::Apprentice); // true

    let mut count = HashMap::new();
    for r in &ranks {
        *count.entry(*r).or_insert(0) += 1;
    }
    println!("{:?}", count.get(&Rank::Mage)); // Some(2)
}
```

In an enum, the derived order is the order in which you write the variants. In a struct, it compares field by field, top to bottom.

Why are there `PartialEq` and `Eq`? Because of decimals: `f64::NAN == f64::NAN` is `false`, so `f64`s are only "partially" comparable. That is why you cannot `sort()` a `Vec<f64>` directly.

## `Display`, for real this time

In the Error Swamp you implemented `Display` following a recipe. Now you can read all of it: `Display` is a trait with one required method, `fmt`. When you write `{}`, Rust calls that method. It cannot be derived, because only you know how your type should look to a person.

## `Default` and the `..` syntax

```rust
#[derive(Debug, Default)]
struct Settings {
    volume: u32,
    muted: bool,
    name: String,
}

fn main() {
    let basic = Settings::default();
    println!("{} {} '{}'", basic.volume, basic.muted, basic.name); // 0 false ''

    let custom = Settings { volume: 7, ..Default::default() };
    println!("{} {} '{}'", custom.volume, custom.muted, custom.name); // 7 false ''
}
```

The derived `Default` sets every field to its default value: `0`, `false`, empty text, empty `Vec`. With `..Default::default()` you give only the fields you care about and the rest is filled in.

## Operators: the `Add` trait

`+` is a trait too: `std::ops::Add`. If you implement it, you can add your types:

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coins(u32);

impl Add for Coins {
    type Output = Coins;

    fn add(self, other: Coins) -> Coins {
        Coins(self.0 + other.0)
    }
}

fn main() {
    let total = Coins(3) + Coins(4);
    println!("{total:?}"); // Coins(7)
    println!("{}", total == Coins(7)); // true
}
```

`type Output = Coins;` is an **associated type**: the trait lets each implementation say which type the sum gives. Here, adding two `Coins` gives another `Coins`. The same exists for `-` (`Sub`), `*` (`Mul`) and the other operators.

## Mission

One question, two gaps and a bag of gold that knows how to add itself up.
