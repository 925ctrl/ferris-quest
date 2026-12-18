---
title: "Async blocks, closures and traits"
summary: "async beyond functions: async move blocks, async closures, impl Future and async fn in traits."
zone: 10
order: 5
xp: 80
exercises: [asyncb-quiz, asyncb-fill, async-gates]
---

`async fn` is the most common way to create futures, but not the only one. In this lesson you will see the rest of the language's tools: async blocks, closures and traits. They all follow the same idea: they produce a future that does nothing until someone runs it.

Every example uses the same old `block_on`, at the end of each block.

## `async` blocks

An `async { ... }` block is an expression that creates a future on the spot, without declaring a function. With `move`, the block takes ownership of what it uses, just like a closure:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn count_arrows(quiver: &[u32]) -> u32 {
    quiver.iter().sum()
}

fn main() {
    let quiver = vec![3, 5, 2];
    let archer = String::from("Ana");

    let report = async move {
        let arrows = count_arrows(&quiver).await;
        format!("{archer} has {arrows} arrows")
    };

    println!("{}", block_on(report));
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}
```

A detail: inside an `async` block you can use `?`, but the compiler does not know the block's error type. You tell it in the last value: `Ok::<u32, String>(total)`.

## Returning `impl Future`

`async fn f() -> T` is almost the same as `fn f() -> impl Future<Output = T>`. The second form is useful when you want to do something **right away**, before creating the future:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn fetch_scroll(id: u32) -> impl Future<Output = String> {
    println!("scroll {id} requested"); // this happens on the call, not on the wait
    async move { format!("scroll no. {id}") }
}

fn main() {
    let scroll = fetch_scroll(7);
    println!("{}", block_on(scroll));
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}
```

## `async` closures

A closure can be async too: `async |x| ...`. Calling it returns a future. To take them as parameters you use the traits **`AsyncFn`**, **`AsyncFnMut`** and **`AsyncFnOnce`**, the async cousins of `Fn`, `FnMut` and `FnOnce`:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn for_each_gate(gates: &[&str], check: impl AsyncFn(&str) -> bool) -> usize {
    let mut open = 0;
    for gate in gates {
        if check(gate).await {
            open += 1;
        }
    }
    open
}

fn main() {
    let password = String::from("dragon");
    let open = block_on(for_each_gate(&["north", "south", "east"], async |gate| {
        gate.len() <= 4 && !password.is_empty()
    }));
    println!("open gates: {open}"); // 1
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}
```

The closure borrows `password` like any closure, and `.await` can be used inside it.

## `async fn` in traits

A trait can have `async` methods, and each type implements them its own way:

```rust
use std::pin::pin;
use std::task::{Context, Poll, Waker};

trait Sentinel {
    async fn allows(&self, visitor: &str) -> bool;
}

struct Password(String);
struct GuestList(Vec<String>);

impl Sentinel for Password {
    async fn allows(&self, visitor: &str) -> bool {
        visitor == self.0
    }
}

impl Sentinel for GuestList {
    async fn allows(&self, visitor: &str) -> bool {
        self.0.iter().any(|name| name == visitor)
    }
}

async fn both_allow(a: &impl Sentinel, b: &impl Sentinel, visitor: &str) -> bool {
    a.allows(visitor).await && b.allows(visitor).await
}

fn main() {
    let gate = Password(String::from("Leo"));
    let list = GuestList(vec![String::from("Ana"), String::from("Leo")]);
    println!("{}", block_on(both_allow(&gate, &list, "Leo"))); // true
    println!("{}", block_on(both_allow(&gate, &list, "Ana"))); // false
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}
```

Two limitations worth knowing:

- A trait with `async fn` **cannot be used as `dyn Trait`**: each implementation returns a future of a different type. You use it with generics (`impl Sentinel`), as here.
- If the trait is `pub`, the compiler warns with the `async_fn_in_trait` lint: whoever uses it cannot require the futures to be `Send` (something tokio asks for when spreading tasks across threads). In your own code you can turn it off with `#[allow(async_fn_in_trait)]`; libraries usually write the long form, `fn allows(&self, ...) -> impl Future<Output = bool> + Send`.

## Mission

A question, an `async move` block to complete and the citadel gates, with their async guardians and a retry with an async closure.
