---
title: "Enums with data"
summary: "Variants that carry values inside."
zone: 3
order: 5
xp: 60
exercises: [enum-data-quiz, enum-data-order, enum-data-price]
---

What makes Rust enums so powerful is that **each variant can carry data**, and each one its own.

```rust
enum Field {
    Empty,
    Planted(String),
    Fenced { width: u32, height: u32 },
}

fn describe(field: &Field) -> String {
    match field {
        Field::Empty => String::from("An empty field"),
        Field::Planted(crop) => format!("A field of {crop}"),
        Field::Fenced { width, height } => format!("A pen of {} m²", width * height),
    }
}

fn main() {
    let farm = [
        Field::Empty,
        Field::Planted(String::from("wheat")),
        Field::Fenced { width: 4, height: 3 },
    ];
    for field in &farm {
        println!("{}", describe(field));
    }
}
```

The three variants are different:

- `Empty` carries nothing.
- `Planted(String)` carries one value, like a tuple struct.
- `Fenced { width, height }` carries named fields, like a struct.

But all three are the **same type**, `Field`, so they fit in the same array and the same function accepts them. With structs you would need three different types.

## Getting the data out with `match`

To read a variant's data, the `match` **unpacks** it into variables. In the `Field::Planted(crop)` arm, `crop` takes the `String` inside. In the `Fenced` arm, `width` and `height` take the values of the fields with the same names.

Since `describe` takes `&Field`, those variables are references to the data: the `match` keeps nothing, it only looks.

## A game example

Enums with data are perfect for describing **actions** or **messages**, where each kind brings different information:

```rust
enum Command {
    Water,
    Plant(String),
    Sell { item: String, amount: u32 },
}

fn run(command: Command) {
    match command {
        Command::Water => println!("You water the fields"),
        Command::Plant(seed) => println!("You plant {seed}"),
        Command::Sell { item, amount } => println!("You sell {amount} {item}"),
    }
}

fn main() {
    run(Command::Plant(String::from("tomatoes")));
    run(Command::Sell { item: String::from("eggs"), amount: 12 });
    run(Command::Water);
}
```

Here `run` takes the `Command` by value, so the `match` can **move** the `String` inside into `seed` or `item`.

## Mission

One question, an enum to put in order and a shop that puts a price on every product.
