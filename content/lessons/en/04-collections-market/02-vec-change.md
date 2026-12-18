---
title: "Changing and looping over a Vec"
summary: "pop, remove, insert, sort and loops that read or change every element."
zone: 4
order: 2
xp: 60
exercises: [vec-change-quiz, vec-fill-iter-mut, vec-discount]
---

A market stall never stops changing: products arrive, get sold, get rearranged. `Vec` has methods for all of that.

## Taking elements out and putting them in

```rust
fn main() {
    let mut queue = vec!["Ana", "Luis", "Marta"];

    let last = queue.pop();
    println!("{last:?}"); // Some("Marta")

    let first = queue.remove(0);
    println!("{first}"); // Ana

    queue.insert(0, "Pablo");
    println!("{queue:?}"); // ["Pablo", "Luis"]

    println!("{}", queue.contains(&"Luis")); // true
}
```

- `pop()` takes out the **last** element and returns it in an `Option`: `None` if the vector was empty.
- `remove(i)` takes out the element at position `i` and shifts the following ones one position forward. If `i` does not exist, it panics.
- `insert(i, x)` puts `x` at position `i` and pushes the rest back.
- `contains(&x)` says whether the vector has that value. It takes a reference.

## Sorting

`sort()` sorts the vector from lowest to highest, and `reverse()` flips it:

```rust
fn main() {
    let mut prices = vec![7, 2, 9, 4];
    prices.sort();
    println!("{prices:?}"); // [2, 4, 7, 9]
    prices.reverse();
    println!("{prices:?}"); // [9, 7, 4, 2]
}
```

Both change the vector in place, so they need `mut`.

## Looping to read

To read every element without taking the vector, loop over a **reference** to the vector with `for`:

```rust
fn main() {
    let fruits = vec![String::from("melon"), String::from("pineapple")];
    for fruit in &fruits {
        println!("Selling {fruit}");
    }
    println!("Still {} fruits", fruits.len());
}
```

On each turn, `fruit` is a borrowed `&String`. If you wrote `for fruit in fruits` (without `&`), the loop would take the vector and you could not use it afterwards.

## Looping to change

To change every element, loop over a **mutable reference** with `&mut`. Inside the loop, `*` reaches the real value:

```rust
fn main() {
    let mut prices = vec![10, 20, 30];
    for price in &mut prices {
        *price += 1;
    }
    println!("{prices:?}"); // [11, 21, 31]
}
```

`price` is a `&mut u32`: a mutable reference to the element, not a copy. That is why `*price += 1` changes the vector.

## Do not change a Vec while it is borrowed

The borrowing rules protect vectors too. While you hold a reference to an element, you cannot change the vector:

```rust compile_fail=E0502
fn main() {
    let mut stock = vec![1, 2, 3];
    let first = &stock[0];
    stock.push(4);
    println!("{first}");
}
```

Why so strict? When a `Vec` grows it may run out of room, and then it copies all its elements to a bigger chunk of the heap and frees the old one. `first` would point to freed memory. Rust stops it before it happens.

## Mission

One question, one gap and a sale for the whole stall.
