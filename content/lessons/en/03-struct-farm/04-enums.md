---
title: "Enums"
summary: "A type that is one thing or another: variants."
zone: 3
order: 4
xp: 50
exercises: [enum-quiz, enum-fill-variant, enum-season]
---

A struct says "this has **A and B and C**". An **enum** (enumeration) says "this is **A or B or C**". Each option is a **variant**.

```rust
#[derive(Debug)]
enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

fn main() {
    let now = Season::Autumn;
    println!("It is {now:?}");
    let year = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];
    println!("The year has {} seasons", year.len());
}
```

Variants are written `EnumName::Variant`. (The `year` array holds all four: they are all the same type, `Season`.) A value of type `Season` is always **exactly one** of the four, never anything else: there is no "empty" season and no fifth season by mistake.

## Comparing variants

With `#[derive(PartialEq)]` you can compare with `==`:

```rust
#[derive(PartialEq)]
enum Weather {
    Sunny,
    Rainy,
}

fn needs_watering(weather: Weather) -> bool {
    weather == Weather::Sunny
}

fn main() {
    println!("Water? {}", needs_watering(Weather::Sunny));
    println!("Water? {}", needs_watering(Weather::Rainy));
}
```

## Enums inside structs

Enums combine with structs. Every animal on the farm has a species, which is one of a few possible ones:

```rust
#[derive(Debug)]
enum Species {
    Cow,
    Chicken,
    Sheep,
}

#[derive(Debug)]
struct Animal {
    name: String,
    species: Species,
}

fn main() {
    let animal = Animal {
        name: String::from("Clotilde"),
        species: Species::Chicken,
    };
    println!("{} is of the species {:?}", animal.name, animal.species);
    println!("Other species: {:?} and {:?}", Species::Cow, Species::Sheep);
}
```

Using an enum instead of a `String` like `"chicken"` avoids silly mistakes: with a text, nothing stops you writing `"chiken"`. With the enum, the compiler only accepts variants that exist.

## Methods on enums

Like structs, enums can have an `impl` block. To decide what to do depending on the variant you need `match`, which you will study in depth in two lessons. Here is a preview:

```rust
#[derive(Debug)]
enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    fn next(&self) -> Season {
        match self {
            Season::Spring => Season::Summer,
            Season::Summer => Season::Autumn,
            Season::Autumn => Season::Winter,
            Season::Winter => Season::Spring,
        }
    }
}

fn main() {
    let now = Season::Winter;
    println!("After {:?} comes {:?}", now, now.next());
}
```

Each `Variant => value` line is an **arm**: if `self` is that variant, the `match` is worth whatever is to the right of `=>`.

## Mission

One question, a variant to fill in and your first `match` over the seasons.
