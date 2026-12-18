---
title: "Recursion, hygiene and exporting"
summary: "Macros that call themselves, why their variables do not clash with yours and how to share them between crates."
zone: 11
order: 3
xp: 80
exercises: [hygiene-quiz, macro-order, macro-count]
---

You already know how to write macros with rules and repetitions. In this lesson you will see three ideas that show up in almost every real macro: **recursion**, **hygiene** and how to **export** them so other crates can use them.

## Recursive macros

A macro can invoke itself in its result. Just like a recursive function, it needs a **base case** that stops. This one counts how many tokens it receives:

```rust
macro_rules! count {
    () => {
        0usize
    };
    ($head:tt $($rest:tt)*) => {
        1usize + count!($($rest)*)
    };
}

fn main() {
    println!("{}", count!(sword shield potion)); // 3
    const SLOTS: usize = count!(a b c d);
    println!("{SLOTS}");
}
```

`count!(sword shield potion)` splits the first token (`$head`) from the rest and calls itself with the rest: `1 + count!(shield potion)`, then `1 + 1 + count!(potion)` and finally `1 + 1 + 1 + 0`. Since everything is resolved at compile time, the result even works for a `const`.

`tt` is the most flexible fragment: a single token (`sword`, `+`, `42`) or a whole group in `()`, `[]` or `{}`. Macros that walk their input token by token, like this one, are called *tt munchers*.

With recursion you can also process lists of expressions one at a time:

```rust
macro_rules! min_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let first = $x;
        let rest = min_of!($($rest),+);
        if first < rest { first } else { rest }
    }};
}

fn main() {
    println!("{}", min_of!(8, 3, 5, 9)); // 3
}
```

The compiler limits the recursion depth (128 levels by default), so this is not for huge lists.

## Hygiene: the macro's variables are its own

What happens if a macro declares a variable with the same name as one of yours?

```rust
macro_rules! add_bonus {
    ($score:expr) => {{
        let bonus = 10;
        $score + bonus
    }};
}

fn main() {
    let bonus = 1000;
    let score = add_bonus!(bonus);
    println!("{score}"); // 1010: the outer `bonus` is 1000, the inner one is 10
}
```

They do not clash. Rust macros are **hygienic**: a variable created inside the macro lives in its own "space" and can neither shadow nor read the caller's variables. `$score` is `main`'s `bonus` (worth 1000) and the macro's `bonus` is 10.

The flip side: a macro **cannot** invent a variable that you then use. If you want it to create a named variable, pass it the name as an `ident`:

```rust
macro_rules! make_counter {
    ($name:ident) => {
        let mut $name = 0;
    };
}

fn main() {
    make_counter!(steps);
    steps += 3;
    println!("{steps}");
}
```

Now you wrote `steps`, so it is yours and you can use it afterwards.

`macro_rules!` hygiene applies to local variables and loop labels. Items (functions, types, constants) that a macro generates are visible by name, as you saw with `ranks!` in the previous lesson.

## Exporting macros

By default a macro only exists from its definition to the end of the module, and in its child modules. To use it from other crates, mark it with `#[macro_export]`: it ends up at the crate **root**, and others import it like any item, `use my_crate::bag;`.

Inside an exported macro there is a catch: the code it generates is expanded in the crate **of whoever uses it**, where your functions are not in scope. That is why you use `$crate`, which always means "the crate where the macro was defined":

```rust
pub mod potions {
    pub fn brew(name: &str) -> String {
        format!("potion of {name}")
    }
}

#[macro_export]
macro_rules! brew {
    ($name:expr) => {
        $crate::potions::brew($name)
    };
}
```

For the same reason, library macros use full paths like `::std::collections::HashMap` instead of trusting that the caller has a `use`.

## Seeing what a macro generates

When a macro does not do what you expect, the most useful thing is to look at its expansion. The `cargo expand` tool (install it with `cargo install cargo-expand`) prints your code with every macro expanded. And if your macro needs to reject an input, it can produce `compile_error!("message")` in a rule to give a clear error.

## Mission

A question about hygiene, a recursive macro to put in order and your own `count!` and `max_all!`.
