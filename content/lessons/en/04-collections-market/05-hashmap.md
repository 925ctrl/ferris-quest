---
title: "HashMap"
summary: "Storing values by name: insert, get, remove and looping."
zone: 4
order: 5
xp: 60
exercises: [hashmap-quiz, hashmap-fill-get, hashmap-price-list]
---

A `Vec` finds its elements by **position**: number 0, number 1, number 2... But at the market you ask "how much is the watermelon?", not "how much is product number 7?". That is what `HashMap<K, V>` is for: it stores **key → value** pairs and finds a value by its key very fast.

Unlike `Vec`, `HashMap` is not always available: you have to bring it in with `use`.

```rust
use std::collections::HashMap;

fn main() {
    let mut prices = HashMap::new();
    prices.insert(String::from("watermelon"), 6);
    prices.insert(String::from("lemon"), 1);
    println!("{} products", prices.len());
}
```

All the keys are of the same type (here `String`) and so are all the values (here an integer). Just like with `Vec`, the first `insert` tells Rust which types they are.

## Reading a value

`get(&key)` returns an `Option`, because the key may not be there:

```rust
use std::collections::HashMap;

fn main() {
    let mut prices: HashMap<&str, u32> = HashMap::new();
    prices.insert("watermelon", 6);

    match prices.get("watermelon") {
        Some(price) => println!("The watermelon costs {price}"),
        None => println!("There is no watermelon"),
    }

    let kiwi = prices.get("kiwi").copied().unwrap_or(0);
    println!("The kiwi costs {kiwi}");
    println!("{}", prices.contains_key("lemon")); // false
}
```

- `get` gives an `Option<&u32>`: a reference to the value, which stays inside the map.
- `copied()` turns that `Option<&u32>` into an `Option<u32>` by copying the number, and `unwrap_or(0)` gives 0 if it was not there.
- `contains_key` only answers yes or no.

## Inserting the same key again

Each key appears **only once**. If you insert a key that already exists, the new value replaces the old one, and `insert` gives you back the old one:

```rust
use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    stock.insert("pear", 10);
    let old = stock.insert("pear", 4);
    println!("{old:?}"); // Some(10)
    println!("{:?}", stock.get("pear")); // Some(4)

    let gone = stock.remove("pear");
    println!("{gone:?} {}", stock.len()); // Some(4) 0
}
```

`remove(&key)` takes the pair out and returns the value in an `Option`.

## Looping over a HashMap

With `for` you go over the pairs as `(key, value)` tuples:

```rust
use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    stock.insert("grape", 30);
    stock.insert("coconut", 2);
    stock.insert("fig", 12);

    for (fruit, amount) in &stock {
        println!("{fruit}: {amount}");
    }
}
```

Important: **the order is not guaranteed**. A `HashMap` arranges its keys its own way to find them fast, and the order can change from one run to the next. If you need an order, copy the keys into a `Vec` and sort it.

## Ownership in a HashMap

Just like a `Vec`, the map owns what it holds. If you insert a `String`, it is moved in:

```rust compile_fail=E0382
use std::collections::HashMap;

fn main() {
    let mut owners = HashMap::new();
    let name = String::from("Rosa");
    owners.insert(name, 3);
    println!("{name}");
}
```

## Mission

One question, one gap and the stall's price list.
