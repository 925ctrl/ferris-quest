---
title: "Visibility: pub"
summary: "What is visible from outside a module: functions, fields, variants, pub(crate) and pub(super)."
zone: 8
order: 2
xp: 60
exercises: [vis-quiz, vis-fill, vis-account]
---

In the previous lesson you saw that everything in a module is private unless it has `pub`. Now let's look carefully at what `pub` opens and what it does not, because that decision is what separates the **public part** of your code (what others use) from the **details** (what you can change whenever you want).

## Private functions

Calling something private from outside is a compile error:

```rust compile_fail=E0603
mod vault {
    fn open() -> u32 {
        100
    }
}

fn main() {
    println!("{}", vault::open());
}
```

The compiler says `function open is private`. The full rule is:

- From **inside** a module (and from its children) everything is visible.
- From **outside**, only what has `pub`, and only if every module along the way is visible too.

## Structs: fields go separately

Putting `pub` on a struct makes **the type** visible, but each field stays private until you give it its own `pub`:

```rust compile_fail=E0616
mod bank {
    pub struct Account {
        pub owner: String,
        balance: u32,
    }

    pub fn open(owner: &str) -> Account {
        Account { owner: owner.to_string(), balance: 0 }
    }
}

fn main() {
    let acc = bank::open("Ana");
    println!("{}", acc.owner); // fine: `owner` is pub
    println!("{}", acc.balance); // error: `balance` is private
}
```

What is this good for? Protecting the rules of your type. If nobody outside can touch `balance`, nobody can leave it at an impossible value. Every change goes through your methods, which check whatever is needed:

```rust
mod bank {
    pub struct Account {
        pub owner: String,
        balance: u32,
    }

    impl Account {
        pub fn open(owner: &str) -> Self {
            Account { owner: owner.to_string(), balance: 0 }
        }

        pub fn deposit(&mut self, amount: u32) {
            self.balance += amount;
        }

        pub fn withdraw(&mut self, amount: u32) -> Result<(), String> {
            if amount > self.balance {
                return Err(String::from("not enough balance"));
            }
            self.balance -= amount;
            Ok(())
        }

        pub fn balance(&self) -> u32 {
            self.balance
        }
    }
}

fn main() {
    let mut acc = bank::Account::open("Ana");
    acc.deposit(30);
    println!("{:?}", acc.withdraw(50)); // Err("not enough balance")
    println!("{} has {}", acc.owner, acc.balance()); // Ana has 30
}
```

An important detail: if a struct has any private field, it **cannot be created** from outside with `Account { ... }`. You have to use a constructor like `open`. That is why types with rules usually have a `new` or similar.

A field and a method can have the same name (`balance`): `acc.balance` would be the field and `acc.balance()` the method. It is the usual way to provide a **getter**, which lets people read but not write.

## Enums: all or nothing

Enums are the other way around: if the enum is `pub`, **all its variants** are public. An enum with hidden variants could not be used in a complete `match`, so it would make no sense:

```rust
mod weather {
    pub enum Sky {
        Sunny,
        Rainy(u32),
    }
}

fn main() {
    for day in [weather::Sky::Sunny, weather::Sky::Rainy(12)] {
        match day {
            weather::Sky::Sunny => println!("to the beach!"),
            weather::Sky::Rainy(mm) => println!("{mm} mm of rain"),
        }
    }
}
```

## `pub(crate)` and `pub(super)`

Sometimes something has to be visible in more places than its module, but not to the whole world. For that there are in-between visibilities:

| You write | Visible from |
| --- | --- |
| (nothing) | The module and its children. |
| `pub(super)` | Also the parent module. |
| `pub(crate)` | The whole crate, but not other crates that use it. |
| `pub` | Anyone. |

```rust
mod workshop {
    pub mod stock {
        pub(crate) fn count() -> u32 {
            7
        }

        pub(super) fn reorder() -> String {
            format!("order {} more", 10 - count())
        }
    }

    pub fn morning_check() -> String {
        stock::reorder() // `workshop` is the parent of `stock`
    }
}

fn main() {
    println!("{}", workshop::stock::count()); // pub(crate): visible in the whole crate
    println!("{}", workshop::morning_check());
}
```

`pub(crate)` is very common in libraries: the code helps itself across modules without those helpers becoming part of what gets published.

## A good habit

Start with everything private and open only what is needed. What is `pub` is a promise: others will use it, and changing it breaks their code. What is private you can rewrite tomorrow without anyone noticing.

## Mission

A question, some gaps with visibilities and an account at the workshop bank that nobody can push below zero.
