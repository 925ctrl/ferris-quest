---
title: "Repetitions"
summary: "Macros that accept any number of arguments with $(...),* and how to write your own vec!."
zone: 11
order: 2
xp: 80
exercises: [repeat-quiz, repeat-fill, macro-maps]
---

`println!` accepts one, two or twenty arguments. So does `vec![1, 2, 3]`. With the rules from the previous lesson you would have to write one rule for each amount. **Repetitions** solve that: a pattern that matches "this, as many times as needed".

## `$( ... ),*`

This is how you write your own version of `vec!`:

```rust
macro_rules! bag {
    ( $( $item:expr ),* ) => {{
        #[allow(unused_mut)]
        let mut items = Vec::new();
        $(
            items.push($item);
        )*
        items
    }};
}

fn main() {
    let empty: Vec<u32> = bag![];
    let potions = bag!["health", "mana", "strength"];
    println!("{empty:?} {potions:?}");
}
```

There are two repetitions working together:

- In the pattern, `$( $item:expr ),*` means "zero or more expressions separated by commas". Each one is stored in `$item`.
- In the result, `$( items.push($item); )*` repeats that code **once for every `$item`** captured.

So `bag!["health", "mana", "strength"]` expands to three `push` calls. And `bag![]` to none: then `items` would not need `mut`, and the compiler would warn. `#[allow(unused_mut)]` turns that warning off for that line only, something very common inside macros.

## The three repeaters

The symbol at the end says how many times it may appear:

| Repeater | Meaning |
| --- | --- |
| `*` | zero or more |
| `+` | one or more |
| `?` | zero or one (optional) |

Between the `)` and the repeater goes the **separator**, if any: `$( ... ),*` separates with commas, `$( ... );*` with semicolons, and `$( ... )*` with nothing.

A very common trick: accepting an optional **trailing comma** with `$(,)?`, just like `vec![1, 2, 3,]` does:

```rust
macro_rules! total {
    ( $( $n:expr ),+ $(,)? ) => {
        0 $( + $n )+
    };
}

fn main() {
    println!("{}", total!(1, 2, 3));
    println!("{}", total!(10, 20,));
}
```

Here `+` forces you to pass at least one number (`total!()` does not compile), and `0 $( + $n )+` expands to `0 + 1 + 2 + 3`.

## Several variables in the same repetition

A repetition can capture several things at once, as long as they are repeated together in the result. For example, `key => value` pairs:

```rust
use std::collections::HashMap;

macro_rules! prices {
    ( $( $item:literal => $coins:expr ),* $(,)? ) => {{
        let mut map = HashMap::new();
        $(
            map.insert($item, $coins);
        )*
        map
    }};
}

fn main() {
    let shop = prices! {
        "sword" => 30,
        "shield" => 25,
    };
    println!("the sword costs {}", shop["sword"]);
}
```

`$item` and `$coins` are captured the same number of times, so they can be repeated together. If you mixed in one repetition variables that appear a different number of times, the compiler would tell you with `meta-variable repeats N times, but M repeats M times`.

## Generating items with repetitions

Repetitions also work for creating definitions. This macro creates one constant per name:

```rust
macro_rules! ranks {
    ( $( $name:ident = $value:expr ),* ) => {
        $(
            const $name: u32 = $value;
        )*
    };
}

ranks!(BRONZE = 1, SILVER = 2, GOLD = 3);

fn main() {
    println!("gold is worth {}", GOLD * 100 + SILVER * 10 + BRONZE);
}
```

## Mission

A question about repeaters, a few gaps in a macro with a repetition and your own `hashmap!` and `sum!`.
