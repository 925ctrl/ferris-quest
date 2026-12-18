---
title: "Generic functions"
summary: "One function for many types with <T> and a first trait bound."
zone: 6
order: 1
xp: 60
exercises: [gen-quiz, gen-fill, gen-tools]
---

Welcome to the Trait Tower. Each floor keeps an idea for writing code that works for **many types** without repeating it. We start at the bottom: generics.

## The problem: repeated code

You want the largest number in a list and the last letter in alphabetical order. With what you know, you write two almost identical functions:

```rust
fn largest_number(list: &[i32]) -> &i32 {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn largest_letter(list: &[char]) -> &char {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("{}", largest_number(&[34, 50, 25]));
    println!("{}", largest_letter(&['t', 'o', 'w', 'e', 'r']));
}
```

The only thing that changes is the type. If tomorrow you need the same for `f64` or `&str`, that would be one more copy.

## `<T>`: a placeholder type

A **generic** is a name that stands in for a type. It is declared between `<>` after the function's name, and then used like any type. By convention it is called `T`:

```rust compile_fail=E0369
fn largest<T>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("{}", largest(&[34, 50, 25]));
}
```

Almost. The compiler complains: `>` cannot be used with `T`. It is right: `T` could be **any** type, including one that cannot be compared, like a struct of yours. Rust does not let you use something that might not exist.

## Trait bounds: putting conditions on `T`

You have to say "`T` can be any type, **as long as** it can be compared with `<` and `>`". That ability has a name: the `PartialOrd` trait. You write `T: PartialOrd`, and it is called a **trait bound**:

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("{}", largest(&[34, 50, 25])); // 50
    println!("{}", largest(&['t', 'o', 'w', 'e', 'r'])); // w
    println!("{}", largest(&[1.5, 0.2])); // 1.5
    println!("{}", largest(&["frog", "toad", "heron"])); // toad
}
```

One single function, four types. Rust generates a version for each type you use behind the scenes, so it is just as fast as writing the copies by hand.

Other traits you will often need as bounds:

- `PartialEq`: can be compared with `==` and `!=`.
- `Clone`: can be copied with `.clone()`.
- `Copy`: copies itself, like numbers.

You will see what a trait is exactly in the next lessons.

## Several generics and generics without conditions

If the function does nothing with the values except move them, it needs no bounds. And there can be more than one generic:

```rust
fn swap<A, B>(pair: (A, B)) -> (B, A) {
    (pair.1, pair.0)
}

fn main() {
    println!("{:?}", swap((1, "one"))); // ("one", 1)
    println!("{:?}", swap(('x', 2.5))); // (2.5, 'x')
}
```

`A` and `B` can be different types or the same one. Since `swap` only switches them around, any type works.

## Mission

One question, one gap and three generic tools for the tower.
