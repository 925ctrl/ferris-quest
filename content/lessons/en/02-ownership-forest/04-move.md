---
title: "Move, clone and Copy"
summary: "What happens when you assign a value to another variable."
zone: 2
order: 4
xp: 60
exercises: [move-quiz, copy-quiz, move-fix-clone]
---

What happens when you assign one variable to another? It depends on the type, and rule 2 ("one owner") explains it all.

## Move: the value changes owner

```rust compile_fail=E0382
fn main() {
    let sword = String::from("Fire sword");
    let hero_item = sword;
    println!("{sword}");
}
```

The error is `borrow of moved value: sword`. When you write `let hero_item = sword;` the `String` **moves**: now its owner is `hero_item` and `sword` no longer holds anything. Rust will not let you use it.

Why? Remember that a `String` is a pointer to letters on the heap. If Rust copied only the pointer and left both variables valid, there would be two owners of the same letters. When they went out of scope, both would try to free them: a serious bug called a *double free*. By moving the value, only `hero_item` will free them.

```text
let hero_item = sword;

   sword (no longer valid)
       ✗
   hero_item ──────────► "Fire sword" (heap)
```

## clone: a real copy

If you really want two independent `String`s, ask for a copy with `.clone()`. It copies the heap letters too, so each variable owns its own:

```rust
fn main() {
    let sword = String::from("Fire sword");
    let copy = sword.clone();
    println!("{sword} and {copy}");
}
```

Cloning costs time and memory, so Rust never does it for you: it has to be visible in the code.

## Copy: simple types are copied

None of this happens with numbers:

```rust
fn main() {
    let hp = 100;
    let saved_hp = hp;
    println!("{hp} and {saved_hp}");
}
```

Small, fixed-size types that live entirely on the stack are **Copy**: assigning them copies them, because copying them is as cheap as moving them. These are Copy:

- all integers (`i32`, `u8`, `usize`…) and decimals (`f64`…);
- `bool` and `char`;
- tuples and arrays made only of Copy types, such as `(i32, bool)` or `[u8; 4]`.

`String` is **not** Copy, because it has data on the heap.

## Mission

Two questions and a piece of code that uses a value that was already moved.
