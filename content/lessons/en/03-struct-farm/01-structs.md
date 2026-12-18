---
title: "Structs"
summary: "Grouping related data under one name."
zone: 3
order: 1
xp: 50
exercises: [struct-quiz, struct-fill-fields, struct-plant]
---

Welcome to the farm. Here every crop has a name, a number of days until harvest and a price. You could keep each piece of data in a loose variable, but it is easy to lose track of which goes with which. A **struct** groups them under a single name.

```rust
struct Crop {
    name: String,
    days_left: u32,
    price: u32,
}

fn main() {
    let carrot = Crop {
        name: String::from("Carrot"),
        days_left: 3,
        price: 5,
    };
    println!("{}: {} days, {} coins", carrot.name, carrot.days_left, carrot.price);
}
```

- `struct Crop { ... }` **defines** a new type. Each line inside is a **field** with its name and its type.
- `Crop { name: ..., days_left: ..., price: ... }` **creates** a value of that type, an *instance*. You must give every field, in any order.
- `carrot.name` reads a field with a dot.

By convention, struct names are written in `UpperCamelCase` (`Crop`, `FarmAnimal`) and fields in `snake_case`.

## Changing a field

To change a field, the whole instance has to be `mut`. Rust does not let you mark just one field as mutable.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

fn main() {
    let mut tomato = Crop {
        name: String::from("Tomato"),
        days_left: 2,
    };
    tomato.days_left -= 1;
    println!("{} will be ready in {} days", tomato.name, tomato.days_left);
}
```

## Functions that create structs

It is usual to have a function that builds the instance. If a parameter has the same name as the field, you can write just the name: `name` instead of `name: name`. This is called *field init shorthand*.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

fn plant(name: &str, days_left: u32) -> Crop {
    Crop {
        name: String::from(name),
        days_left,
    }
}

fn main() {
    let corn = plant("Corn", 5);
    println!("{} takes {} days", corn.name, corn.days_left);
}
```

## Structs and ownership

A struct **owns** its fields. That is why `name` is a `String` and not a `&str`: the crop keeps its own name. And like any value, a struct can be borrowed: a function that only looks at it takes `&Crop`.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

fn is_ready(crop: &Crop) -> bool {
    crop.days_left == 0
}

fn main() {
    let pumpkin = Crop {
        name: String::from("Pumpkin"),
        days_left: 0,
    };
    println!("{} ready? {}", pumpkin.name, is_ready(&pumpkin));
}
```

If in `main` you had written `is_ready(pumpkin)` with a `Crop` parameter, the crop would have moved into the function and you could not use it again.

## Mission

One question, one gap and your first functions with structs.
