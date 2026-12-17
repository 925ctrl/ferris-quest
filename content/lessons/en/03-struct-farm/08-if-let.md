---
title: "if let and let else"
summary: "Shortcuts for when you only care about one case."
zone: 3
order: 8
xp: 60
exercises: [if-let-quiz, if-let-fill, let-else-feed]
---

Sometimes you only care about **one** pattern and the rest does not matter. With `match` you would have to write an empty `_ => {}` arm:

```rust
fn main() {
    let basket: Option<u32> = Some(3);
    match basket {
        Some(n) => println!("The basket has {n} apples"),
        _ => {}
    }
}
```

## `if let`

`if let` does the same in fewer lines: "if the value fits this pattern, run this".

```rust
fn main() {
    let basket: Option<u32> = Some(3);
    if let Some(n) = basket {
        println!("The basket has {n} apples");
    }
}
```

Notice the order: first the **pattern** (`Some(n)`), then `=` and the **value** (`basket`). You can add an `else` for the other cases:

```rust
enum Field {
    Empty,
    Planted(String),
}

fn check(field: Field) {
    if let Field::Planted(crop) = field {
        println!("{crop} grows here");
    } else {
        println!("Field free for planting");
    }
}

fn main() {
    check(Field::Planted(String::from("pumpkin")));
    check(Field::Empty);
}
```

The price of brevity: `if let` does not check that you cover every case. If each variant needs something different, `match` is better.

## `let else`

The opposite case is very common too: you need the value to carry on, and if it is not there, you leave the function. `let ... else` unpacks the value or runs the `else`, which **must leave** (with `return`, for example):

```rust
fn feed(food: Option<u32>) -> String {
    let Some(kilos) = food else {
        return String::from("No food");
    };
    format!("The animals eat {kilos} kg")
}

fn main() {
    println!("{}", feed(Some(5)));
    println!("{}", feed(None));
}
```

After the `let else`, `kilos` is a normal `u32`, available for the rest of the function. That way the happy path stays on the left, without nesting.

## `while let`

Finally, `while let` repeats a loop as long as the pattern fits. For example, `pop()` takes the last element out of a list and returns `None` when nothing is left:

```rust
fn main() {
    let mut eggs = vec!["white", "brown", "golden"];
    while let Some(egg) = eggs.pop() {
        println!("You pick up a {egg} egg");
    }
}
```

(`vec![...]` creates a list that can grow, a `Vec`. You will study it in the Collections Market.)

## Mission

One question, one gap and a function that uses `let else` to feed the livestock.
