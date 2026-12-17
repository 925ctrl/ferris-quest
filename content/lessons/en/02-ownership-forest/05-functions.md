---
title: "Ownership and functions"
summary: "Passing a value to a function moves it; returning it gives it back."
zone: 2
order: 5
xp: 60
exercises: [fn-move-quiz, fn-order-return, fn-give-back]
---

Passing a value to a function works just like assigning it: Copy types are copied and the rest **are moved**.

## Passing a value moves it

```rust compile_fail=E0382
fn equip(item: String) {
    println!("You equip: {item}");
} // here item goes out of scope and the String is freed

fn main() {
    let shield = String::from("Oak shield");
    equip(shield);
    println!("{shield}");
}
```

When you call `equip(shield)`, the `String` now belongs to the parameter `item`. When `equip` ends, `item` goes out of scope and the text is freed. That is why `shield` cannot be used afterwards.

With a number it does not happen:

```rust
fn heal(hp: i32) -> i32 {
    hp + 20
}

fn main() {
    let hp = 50;
    let new_hp = heal(hp);
    println!("Before {hp}, now {new_hp}");
}
```

## Returning a value moves it too

A function can **give** ownership of a value by returning it:

```rust
fn forge() -> String {
    let blade = String::from("Freshly forged blade");
    blade // moves to whoever called the function
}

fn main() {
    let item = forge();
    println!("You have: {item}");
}
```

So, to use a value inside a function and still have it afterwards, you could pass it in and have the function give it back:

```rust
fn engrave(mut item: String) -> String {
    item.push_str(" (engraved)");
    item
}

fn main() {
    let ring = String::from("Ring");
    let ring = engrave(ring);
    println!("{ring}");
}
```

Notice the `mut` in front of the parameter: `item` is now the owner and can change the text.

It works, but having to return everything you pass in is clumsy. Rust has a much better solution for "using without keeping the value": **references**, in the next quest.

## Mission

A question, some code to put in order and a function that must give back the value it receives.
