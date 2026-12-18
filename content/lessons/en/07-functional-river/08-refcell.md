---
title: "RefCell<T> and Rc<RefCell<T>>"
summary: "Interior mutability: changing shared data with the rules checked at run time."
zone: 7
order: 8
xp: 80
exercises: [refcell-quiz, refcell-fill, refcell-chest]
---

The borrowing rules say: either many read references, or a single write reference. The compiler checks them before running, and that is great. But there are correct situations the compiler cannot prove, such as several owners with `Rc` who need to change the shared data. For those there is `RefCell<T>`.

## Borrows checked at run time

`RefCell<T>` holds a value and keeps track of its borrows **while the program runs**:

- `.borrow()` gives a read borrow (it works like a `&T`).
- `.borrow_mut()` gives a write borrow (it works like a `&mut T`).

And here is the curious part: both are called on a `RefCell` that is **not mutable**. This is called **interior mutability**: the outer value is not `mut`, but the one inside can be changed.

```rust
use std::cell::RefCell;

fn main() {
    let catches = RefCell::new(vec![3, 5]);
    catches.borrow_mut().push(8);
    println!("{:?}", catches.borrow()); // [3, 5, 8]
    println!("{}", catches.borrow().len()); // 3
}
```

`catches` is not `mut` and still we add an 8 to it.

## The rules are still there

`RefCell` does not skip the rules: it only changes **when** they are checked. If you break them, instead of a compile error you get a panic:

```rust should_panic
use std::cell::RefCell;

fn main() {
    let coins = RefCell::new(10);
    let first = coins.borrow_mut();
    let second = coins.borrow_mut();
    println!("{first} {second}");
}
```

Two write borrows at once: a panic with `already borrowed`. That is why a `RefCell`'s borrows should be **short**: use them in a single expression, like `catches.borrow_mut().push(8)`, and the borrow ends at the end of that line.

## `Rc<RefCell<T>>`: shared and changeable

Together, `Rc` gives several owners and `RefCell` lets you change the value. It is the classic pattern for shared data that changes:

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Boat {
    name: String,
    log: Rc<RefCell<Vec<String>>>,
}

impl Boat {
    fn report(&self, event: &str) {
        self.log.borrow_mut().push(format!("{}: {event}", self.name));
    }
}

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let ana = Boat { name: String::from("Ana"), log: Rc::clone(&log) };
    let leo = Boat { name: String::from("Leo"), log: Rc::clone(&log) };

    ana.report("leaves the dock");
    leo.report("sees a heron");
    ana.report("passes the bridge");

    for line in log.borrow().iter() {
        println!("{line}");
    }
}
```

Notice that `report` takes `&self`, not `&mut self`, and still writes to the log. Both boats write to **the same** `Vec`, and at the end everything shows up in order.

## `Cell<T>` for simple values

For `Copy` types, like numbers, there is `Cell<T>`, which is simpler: instead of borrows, it copies the value out with `get()` and replaces it with `set()`. It never panics:

```rust
use std::cell::Cell;

fn main() {
    let visits = Cell::new(0);
    visits.set(visits.get() + 1);
    visits.set(visits.get() + 1);
    println!("{}", visits.get()); // 2
}
```

## When to use them?

Only when needed. If the compiler can check the rules for you (with a normal `&mut`), that is better: errors show up before running. `RefCell` is for when you need to share and change at the same time, typically together with `Rc`.

## Mission

One question, two gaps and the crew's shared chest.
