---
title: "Iterators"
summary: "iter, next, sum, count, max, enumerate and rev."
zone: 4
order: 7
xp: 60
exercises: [iter-quiz, iter-fill-enumerate, iter-stats]
---

You have used `for` throughout this zone to go over vectors, texts and maps. Behind every `for` there is an **iterator**: a value that hands out elements one at a time until they run out.

## `iter` and `next`

`iter()` creates an iterator that lends each element. Its core method is `next()`, which gives the next element in an `Option`: `Some(element)` while there are some left, and `None` when they run out.

```rust
fn main() {
    let stalls = vec!["fruit", "bread", "cheese"];
    let mut it = stalls.iter();
    println!("{:?}", it.next()); // Some("fruit")
    println!("{:?}", it.next()); // Some("bread")
    println!("{:?}", it.next()); // Some("cheese")
    println!("{:?}", it.next()); // None
}
```

The iterator has to be `mut` because it remembers where it is. A `for` does exactly this: it calls `next()` on each turn and stops when it gets `None`. You already used it without knowing, with `split_whitespace().next()`.

There are three ways to get an iterator from a `Vec`, depending on what you want to do with the elements:

- `iter()` **lends** them (`&T`). It is what `for x in &v` does.
- `iter_mut()` lends them so you can **change** them (`&mut T`). It is what `for x in &mut v` does.
- `into_iter()` **takes** them (`T`), and the vector stops existing. It is what `for x in v` does.

## Consuming an iterator

Many methods go over the whole iterator and give you a result. They save you writing the loop:

```rust
fn main() {
    let prices = vec![4, 9, 2, 7];
    let total: u32 = prices.iter().sum();
    println!("Total: {total}"); // 22
    println!("How many: {}", prices.iter().count()); // 4
    println!("Max: {:?}", prices.iter().max()); // Some(9)
    println!("Min: {:?}", prices.iter().min()); // Some(2)
}
```

- `sum()` adds everything up. It needs to know the type of the result, hence `let total: u32`.
- `count()` counts the elements.
- `max()` and `min()` return an `Option`, because an empty iterator has no maximum.

## Numbering with `enumerate`

`enumerate()` turns each element into a `(position, element)` pair. It is perfect when you need to know which turn you are on:

```rust
fn main() {
    let queue = vec!["Ana", "Luis", "Marta"];
    for (i, name) in queue.iter().enumerate() {
        println!("{}. {name}", i + 1);
    }
}
```

## Backwards with `rev`

`rev()` goes backwards. It works with vectors and with ranges too:

```rust
fn main() {
    let offers = vec!["honey", "walnuts", "figs"];
    for offer in offers.iter().rev() {
        println!("{offer}");
    }
    for n in (1..=3).rev() {
        println!("{n}...");
    }
}
```

## Iterators are lazy

An iterator **does nothing** until something asks it for elements: a `for`, `next()`, `sum()`... Creating `prices.iter()` and not using it visits nothing. That is why you can chain steps at no cost: the work only happens at the end, when someone consumes the iterator. In the next lesson you will use that to transform whole lists in one line.

## Mission

One question, one gap and the statistics of a day of sales.
