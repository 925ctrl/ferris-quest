---
title: "macro_rules!"
summary: "What a macro is, how it differs from a function and how to write your own with macro_rules!."
zone: 11
order: 1
xp: 80
exercises: [macro-quiz, macro-fill, macro-spells]
---

Welcome to the Unsafe Dungeon, the deepest zone on the map. Here Rust shows you its most powerful tools: the ones that write code for you (**macros**) and the ones that let you skip the compiler's checks (**unsafe**). We start with macros.

You have been using them since day one: `println!`, `vec!`, `format!`, `assert_eq!`. The `!` gives away that they are not functions. A macro is code that **writes code**: the compiler expands it before checking types, and what is left is normal Rust.

## Why not a function?

A function receives values; a macro receives **pieces of code**. That lets it do things a function cannot:

- Accept a variable number of arguments: `println!("{} and {}", a, b)`.
- Generate whole definitions: structs, `impl` blocks, functions.
- See the code exactly as you wrote it: `assert_eq!` can print the expression that failed.

The price: macros are harder to read, to write and to debug. The golden rule is **use a function whenever it is enough**, and a macro only when it is not.

## Your first macro

Declarative macros are written with `macro_rules!`. Each rule has a **pattern** on the left of `=>` and what it produces on the right:

```rust
macro_rules! greet {
    () => {
        println!("Hello from the dungeon!")
    };
    ($name:expr) => {
        println!("Hello, {}!", $name)
    };
}

fn main() {
    greet!();
    greet!("Ferris");
    let hero = String::from("adventurer");
    greet!(hero);
}
```

What is new:

- `greet!()` matches the first rule (with nothing) and `greet!("Ferris")` the second. They are tried in order, top to bottom, and the first one that matches wins.
- `$name:expr` captures an **expression** and calls it `$name`. `expr` is a *fragment specifier*: it says what kind of code is accepted.
- Rules are separated with `;`.
- You can invoke a macro with `()`, `[]` or `{}`: `vec![1, 2]` and `vec!(1, 2)` are the same. By convention, brackets are used for collections and parentheses for everything else.

## The most common fragments

| Fragment | Captures | Example |
| --- | --- | --- |
| `expr` | an expression | `2 + 3`, `hero.len()` |
| `ident` | a name | `count`, `Player` |
| `ty` | a type | `u32`, `Vec<String>` |
| `literal` | a literal | `42`, `"hello"` |
| `block` | a `{ ... }` block | `{ x + 1 }` |
| `tt` | a *token tree*: one token or a group in brackets | anything |

With `ident` and `ty` a macro can **create** things with the name you give it:

```rust
macro_rules! getter {
    ($field:ident: $ty:ty) => {
        fn $field(&self) -> $ty {
            self.$field
        }
    };
}

struct Monster {
    hp: u32,
    level: u8,
}

impl Monster {
    getter!(hp: u32);
    getter!(level: u8);
}

fn main() {
    let slime = Monster { hp: 30, level: 2 };
    println!("hp {} · level {}", slime.hp(), slime.level());
}
```

Each `getter!` turns into a whole method. Without the macro you would have to write them all by hand.

## Expansion is code substitution

A macro pastes the code it captures as is, and that has an important consequence: if you use `$x` twice, the expression **is evaluated twice**:

```rust
macro_rules! double_bad {
    ($x:expr) => {
        $x + $x
    };
}

macro_rules! double {
    ($x:expr) => {{
        let value = $x;
        value + value
    }};
}

fn roll() -> u32 {
    println!("  (rolling the die)");
    3
}

fn main() {
    println!("bad: {}", double_bad!(roll())); // rolls the die twice
    println!("good: {}", double!(roll())); // rolls it once
}
```

Look at the **double braces** in `double`: the outer ones belong to the rule and the inner ones form a block, which is a single expression with its own `value` variable. It is the usual trick to evaluate each argument only once.

And do not worry about precedence: `$x:expr` behaves as if it had parentheses, so `double!(1 + 2)` gives 6, not 5.

## Where it can be used

A macro must be defined **before** (higher up in the file) where you use it. It can appear wherever an expression, a statement, an item (such as a function) or a pattern goes, depending on what it produces. In lesson 3 you will see how to share them between modules and crates.

## Mission

A question, a few gaps to complete a macro and your first spells: macros that evaluate each argument only once.
