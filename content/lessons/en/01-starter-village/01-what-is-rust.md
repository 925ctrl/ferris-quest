---
title: "What is Rust?"
summary: "A fast and safe language, and why the compiler is your best ally."
zone: 1
order: 1
xp: 30
exercises: [rust-why-quiz, rust-compiler-quiz]
---

Welcome to the Starter Village! I am Ferris, Rust's crab mascot, and I will travel with you.

**Rust** is a programming language. With it you can write command-line programs, web servers, games, operating systems or code that runs on a microcontroller.

## Fast and safe at the same time

For decades you had to choose:

- **fast** languages like C or C++, where a small slip with memory can crash the program or open a security hole;
- **comfortable** languages like Python or JavaScript, which are safer but slower, because a *garbage collector* cleans up memory while the program runs.

Rust gives you both: it is as fast as C and still prevents memory errors. How? With a set of rules called **ownership** that the compiler checks *before* your program runs. You will discover it in zone 2, the Ownership Forest.

## The compiler

Rust is a **compiled** language: you write code in `.rs` files and the **compiler** (`rustc`) turns them into a program your computer runs directly.

```rust
fn main() {
    println!("Rust compiles this program before running it.");
}
```

Rust's compiler is strict, but also very friendly: when something is wrong it tells you what, where and, often, how to fix it. During the course you will read many error messages. They are not a punishment: they are clues.

## How this adventure works

- The world map has 12 zones. Each zone is a path of **quests** (lessons) that ends with a **boss**.
- Every quest has challenges. Beating them earns you XP and coins.
- Code challenges really run in the Rust Playground, with nothing to install.

## Mission

Answer the two questions below to complete your first quest.
