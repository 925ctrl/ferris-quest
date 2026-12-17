---
title: "Methods"
summary: "impl, &self, &mut self and associated functions like new."
zone: 3
order: 2
xp: 60
exercises: [method-self-quiz, method-order-impl, method-barn]
---

In the previous lesson you wrote `is_ready(&pumpkin)`. It works, but it would be more natural to ask the crop itself: `pumpkin.is_ready()`. That is what **methods** are for: functions that live inside the type's `impl` block.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

impl Crop {
    fn is_ready(&self) -> bool {
        self.days_left == 0
    }
}

fn main() {
    let pumpkin = Crop {
        name: String::from("Pumpkin"),
        days_left: 0,
    };
    println!("{} ready? {}", pumpkin.name, pumpkin.is_ready());
}
```

The first parameter of a method is always `self`: the instance it is called on. `&self` is short for `self: &Self`, and `Self` is the type of the `impl` (here, `Crop`).

## Three ways to take `self`

| First parameter | Means | Example |
| --- | --- | --- |
| `&self` | Only looks at the instance. | `is_ready` |
| `&mut self` | Changes it. The variable has to be `mut`. | `grow` |
| `self` | Keeps it: the instance moves and cannot be used afterwards. | `harvest` |

These are the same ownership rules from the previous zone, applied to the dot.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

impl Crop {
    fn grow(&mut self) {
        if self.days_left > 0 {
            self.days_left -= 1;
        }
    }

    fn harvest(self) -> String {
        format!("You harvested: {}", self.name)
    }
}

fn main() {
    let mut wheat = Crop {
        name: String::from("Wheat"),
        days_left: 2,
    };
    wheat.grow();
    wheat.grow();
    println!("{} days left", wheat.days_left);
    println!("{}", wheat.harvest());
}
```

After `wheat.harvest()`, `wheat` no longer exists: the method kept it. That makes sense: you cannot harvest the same wheat twice.

## Associated functions: `new`

A function inside `impl` that does **not** take `self` is an **associated function**. You call it with `::` on the type, like `String::from`. The most common one is called `new` and builds instances:

```rust
struct Crop {
    name: String,
    days_left: u32,
}

impl Crop {
    fn new(name: &str, days_left: u32) -> Self {
        Self {
            name: String::from(name),
            days_left,
        }
    }
}

fn main() {
    let corn = Crop::new("Corn", 5);
    println!("{} takes {} days", corn.name, corn.days_left);
}
```

`new` is not a special Rust keyword: it is just a name everybody uses by habit.

## Mission

A question about `self`, an `impl` to put in order and a silo with its own methods.
