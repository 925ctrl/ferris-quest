---
title: "Weak<T> and cycles"
summary: "References that are not owners, for trees with parents and without memory leaks."
zone: 7
order: 9
xp: 80
exercises: [weak-quiz, weak-fill, weak-river]
---

`Rc` frees the value when the owner count reaches 0. But what happens if two values own each other? Neither ever reaches 0, and the memory is never freed. It is a **memory leak**, and Rust does not prevent it on its own. The solution is `Weak<T>`.

## The problem with cycles

Picture the river as a tree: the source has tributaries, and each tributary has its own. Parents should own their children (if the river disappears, so do its tributaries). But sometimes a child needs to know who its parent is. If the child **owned** the parent with an `Rc`, you would have a cycle: the parent has the child and the child has the parent. Their counts would never drop to 0.

## `Weak`: looking without owning

`Weak<T>` is a reference to a value in an `Rc` that **does not count as an owner**. It does not keep the value alive. So, to use it, you first have to ask whether it still exists:

- `Rc::downgrade(&rc)` creates a `Weak` from an `Rc`.
- `weak.upgrade()` returns an `Option<Rc<T>>`: `Some` if the value is still alive, `None` if it was already freed.

```rust
use std::rc::Rc;

fn main() {
    let lake = Rc::new(String::from("Blue Lake"));
    let glance = Rc::downgrade(&lake);

    println!("{:?}", glance.upgrade()); // Some("Blue Lake")
    println!("owners: {}, glances: {}", Rc::strong_count(&lake), Rc::weak_count(&lake)); // 1, 1

    drop(lake);
    println!("{:?}", glance.upgrade()); // None
}
```

`drop(value)` lets go of a value before its scope ends. The `Weak` did not stop the lake from being freed: it only lets us check whether it is still there.

## A tree with parents

The usual recipe: parents keep their children with `Rc` (they own them), and children keep their parent with `Weak` (they only look). All inside `RefCell`, because the links are changed after the nodes are created:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn node(name: &str) -> Rc<Node> {
    Rc::new(Node {
        name: String::from(name),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

fn main() {
    let source = node("Spring");
    let creek = node("Creek");

    source.children.borrow_mut().push(Rc::clone(&creek));
    *creek.parent.borrow_mut() = Rc::downgrade(&source);

    let parent = creek.parent.borrow().upgrade();
    println!("{} starts at {:?}", creek.name, parent.map(|p| p.name.clone())); // Some("Spring")
    println!("children of {}: {}", source.name, source.children.borrow().len()); // 1

    println!("owners of the spring: {}", Rc::strong_count(&source)); // 1
    println!("owners of the creek: {}", Rc::strong_count(&creek)); // 2
}
```

- `Weak::new()` creates a `Weak` that points to nothing: a freshly created child has no parent yet.
- The spring has **one** owner (the `source` variable): the creek only looks at it.
- The creek has **two** owners: the `creek` variable and the spring's list of children.

When `source` goes away, its count will reach 0, it will be freed, and its list of children with it. No cycles, no leaks.

## Smart pointers in a nutshell

- `Box<T>`: one owner, the value on the heap. For recursive types and trait objects.
- `Rc<T>`: several owners, read-only.
- `RefCell<T>`: interior mutability, rules checked at run time.
- `Rc<RefCell<T>>`: several owners who can change the value.
- `Weak<T>`: looking at an `Rc` without owning it, to break cycles.

## Mission

One question, two gaps and the map of the river's tributaries.
