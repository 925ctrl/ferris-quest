---
title: "Modeling with types"
summary: "Making impossible states impossible: enums with data as state machines, transitions that consume self and layered modules."
zone: 12
order: 8
xp: 80
exercises: [state-quiz, state-order, order-flow]
---

Many bugs are not miscalculations, but **states that should not exist**: an order shipped but not paid, a user "logged in" without a session, a finished game with a pending turn. In Rust you can design your types so that those states **cannot be represented**. It is the most rewarding idea of the whole summit.

## The problem with optional fields

This is how an order is modeled in many languages:

```rust
struct Order {
    items: Vec<String>,
    paid: bool,
    amount: Option<u32>,
    tracking: Option<String>,
}

fn main() {
    // Shipped but not paid, with a tracking number and no amount: nothing stops it.
    let broken = Order { items: vec![], paid: false, amount: None, tracking: Some("XYZ".to_string()) };
    println!("{} {} {:?} {:?}", broken.items.len(), broken.paid, broken.amount, broken.tracking);
}
```

With two `bool`s and two `Option`s there are 16 combinations, and only 3 or 4 make sense. Every function has to check by hand that the order is in a consistent state, and it only takes one that forgets.

## One enum, one state

With an enum each state carries **exactly** the data it makes sense for it to carry:

```rust
#[derive(Debug)]
enum Order {
    Cart { items: Vec<String> },
    Paid { items: Vec<String>, amount: u32 },
    Shipped { items: Vec<String>, tracking: String },
}

fn describe(order: &Order) -> String {
    match order {
        Order::Cart { items } => format!("cart with {} things", items.len()),
        Order::Paid { items, amount } => format!("{} things paid: {amount} coins", items.len()),
        Order::Shipped { items, tracking } => format!("{} things shipped, tracking {tracking}", items.len()),
    }
}

fn main() {
    let order = Order::Shipped { items: vec!["potion".to_string()], tracking: "FQ-1".to_string() };
    println!("{}", describe(&order));
    println!("{:?}", Order::Paid { items: vec![], amount: 10 });
    println!("{}", describe(&Order::Cart { items: vec![] }));
}
```

Now a shipped order **always** has a tracking number, and one in the cart **never** has an amount. There is nothing to check: the type guarantees it, and `match` forces you to handle every state.

## Transitions that consume `self`

State changes are written as methods that **consume** the value and return the next one. If the transition is not allowed, they return an error:

```rust
#[derive(Debug)]
enum Quest {
    Available,
    Active { progress: u32 },
    Done { reward: u32 },
}

impl Quest {
    fn accept(self) -> Result<Quest, String> {
        match self {
            Quest::Available => Ok(Quest::Active { progress: 0 }),
            other => Err(format!("cannot accept a quest that is {other:?}")),
        }
    }

    fn advance(self, steps: u32) -> Result<Quest, String> {
        match self {
            Quest::Active { progress } if progress + steps >= 10 => Ok(Quest::Done { reward: 50 }),
            Quest::Active { progress } => Ok(Quest::Active { progress: progress + steps }),
            other => Err(format!("cannot advance a quest that is {other:?}")),
        }
    }
}

fn main() -> Result<(), String> {
    let quest = Quest::Available.accept()?.advance(4)?.advance(7)?;
    if let Quest::Done { reward } = &quest {
        println!("quest complete: {reward} coins");
    }
    println!("{:?}", quest.accept());
    Ok(())
}
```

By consuming `self`, the old value stops existing: nobody can keep using the "available" quest after accepting it. It is the enum version of lesson 5's typestate: more flexible (the state is decided at runtime, can be stored in a `Vec` or come from a database) in exchange for checking transitions with `match` instead of with the compiler.

## Parse, don't validate (again)

The same idea at the edges: turn incoming data (text, JSON, forms) into types **that can only be valid** as early as possible, and work with those types in the rest of the program. A validated `Email`, an `Order::Paid` with its amount, a `NonZeroU32`. Each check is done once and the compiler remembers the result.

## Layered modules

When the project grows, the folder structure can follow the same core-and-edges idea:

```text
src/
├── main.rs        // wires everything together: reads config, builds adapters, starts
├── domain/        // the core: types like Order, rules, ports (traits). No I/O.
│   ├── mod.rs
│   └── order.rs
├── app.rs         // use cases: "place an order", using the domain and the ports
└── adapters/      // the edges: database, HTTP, files, real clock
    ├── mod.rs
    └── postgres.rs
```

`domain` imports nothing from `adapters`. If the project grows further, each folder can become a crate in a *workspace* (you saw them in the workshop), and then the compiler **prevents** the domain from depending on the database, because the `domain` crate does not even have it among its dependencies.

## Mission

A question about impossible states, a state machine to put in order and the full flow of an order in the summit's shop.
