---
title: "Box<T>"
summary: "Storing on the heap, recursive types and Drop."
zone: 7
order: 6
xp: 70
exercises: [box-quiz, box-fill, box-expr]
---

We have reached the part of the river where the water gets deep: **smart pointers**. A pointer is a value that says where another value is. A `&` reference is the simplest pointer. A smart pointer is a pointer that also **owns** what it points to and does something extra. You already use two without knowing it: `String` and `Vec` are smart pointers to data on the heap.

The simplest one is `Box<T>`.

## A box on the heap

`Box::new(value)` stores the value on the heap. Only the box, a fixed-size pointer, stays on the stack:

```rust
fn main() {
    let depth = Box::new(40);
    println!("{}", depth); // 40
    println!("{}", *depth + 2); // 42
}
```

With `*` you reach the value inside, just like with a reference. Often you do not even need it: `println!` and method calls do it on their own. When the box goes out of scope, what is on the heap is freed too.

Storing a number on the heap does not make much sense. `Box` is mainly used for three things:

1. **Trait objects**: the Tower's `Box<dyn Trait>`, to mix types.
2. **Recursive types**: types that contain themselves.
3. Moving a very large value without copying it: only the box moves.

## Recursive types

A list of stops along the river: each stop has a name and "the rest of the list":

```rust compile_fail=E0072
enum Route {
    Stop(String, Route),
    End,
}

fn main() {
    let _r = Route::End;
}
```

The compiler cannot work out the size of `Route`: a `Route` contains a `Route`, which contains a `Route`... forever. With a box, the size is fixed: a `Stop` is a `String` plus a pointer.

```rust
enum Route {
    Stop(String, Box<Route>),
    End,
}

fn count(route: &Route) -> u32 {
    match route {
        Route::Stop(_, rest) => 1 + count(rest),
        Route::End => 0,
    }
}

fn names(route: &Route) -> String {
    match route {
        Route::Stop(name, rest) => format!("{name} -> {}", names(rest)),
        Route::End => String::from("end"),
    }
}

fn main() {
    let route = Route::Stop(
        String::from("Mill"),
        Box::new(Route::Stop(String::from("Bridge"), Box::new(Route::End))),
    );
    println!("{} stops: {}", count(&route), names(&route));
}
```

It prints `2 stops: Mill -> Bridge -> end`. Functions on recursive types are usually recursive too: they handle one case and call themselves with the rest. In `count(rest)`, `rest` is a `&Box<Route>`, and Rust turns it into a `&Route` on its own.

The same trick works for trees, like a math expression where each operation has two sides:

```rust
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> i64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
    }
}

fn main() {
    // 2 + 3 * 4
    let e = Expr::Add(
        Box::new(Expr::Num(2)),
        Box::new(Expr::Mul(Box::new(Expr::Num(3)), Box::new(Expr::Num(4)))),
    );
    println!("{}", eval(&e)); // 14
}
```

## `Drop`: cleaning up at the end

When a value goes out of scope, Rust calls its `drop` method, from the `Drop` trait. That is how `Box`, `String` and `Vec` free their memory. You can implement it to see when it happens:

```rust
struct Raft {
    name: String,
}

impl Drop for Raft {
    fn drop(&mut self) {
        println!("The raft {} sinks", self.name);
    }
}

fn main() {
    let _a = Raft { name: String::from("Ana") };
    {
        let _b = Raft { name: String::from("Leo") };
        println!("Leo sails");
    }
    println!("Ana keeps sailing");
}
```

It prints "Leo sails", "The raft Leo sinks", "Ana keeps sailing" and, when `main` ends, "The raft Ana sinks". You never need to call `drop` by hand: Rust does it for you, always, at the right moment.

## Mission

One question, two gaps and a tree-shaped calculator.
