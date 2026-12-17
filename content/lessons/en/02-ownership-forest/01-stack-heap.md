---
title: "Where does data live?"
summary: "Why Rust needs ownership: the stack, the heap and memory."
zone: 2
order: 1
xp: 40
exercises: [memory-why-quiz, stack-heap-quiz]
---

Welcome to the Ownership Forest. This is home to the idea that makes Rust different from almost every other language. Before you see it, you need to understand a problem: **memory**.

## The memory problem

While a program runs, it keeps its data in the computer's memory. That memory has to be requested and, once it is no longer used, given back. Languages solve this in three ways:

- **Garbage collector** (in Java, Python, JavaScript, Go…): a process that runs every now and then, looks for memory nobody uses any more and frees it. It is convenient, but it uses resources while the program runs.
- **By hand** (C, C++): the programmer requests and frees memory. It is fast, but one slip causes serious bugs: freeing twice, using memory that was already freed, or forgetting to free it.
- **Ownership** (Rust): a set of rules the **compiler** checks. If you follow them, memory is freed on its own at exactly the right moment. If you do not, the program does not compile. There is no collector and it costs nothing at run time.

Ownership is the topic of this whole zone. First, two places where data lives.

## The stack

The **stack** works like a stack of plates: the last one you put on is the first one you take off. It is very fast, but it only takes data whose **size is known at compile time**: an `i32` always takes 4 bytes, a `bool` 1 byte, a `[u8; 3]` 3 bytes.

When you call a function, its variables are pushed onto the stack; when it ends, they are all popped at once.

## The heap

The **heap** is for data whose size is not known at compile time or that can grow, such as a text the user types. Requesting memory on the heap is slower: the system looks for a free spot big enough and gives you its address, a **pointer**. The pointer does have a fixed size, so it is stored on the stack.

`String` is a text that can grow, so its letters live on the heap:

```rust
fn main() {
    let level = 7; // an i32: fixed size, lives on the stack
    let mut name = String::from("Ferris"); // the letters live on the heap
    name.push_str(" the crab"); // the text grows
    println!("{name} is at level {level}");
}
```

In memory it looks like this:

```text
   stack                          heap
┌────────────────┐
│ level: 7       │
├────────────────┤          ┌──────────────────────┐
│ name: pointer ─┼────────► │ Ferris the crab      │
│       length   │          └──────────────────────┘
│       capacity │
└────────────────┘
```

The key question is: **who** gives the heap memory back when `name` is no longer used, and **when**? In Rust the answer comes from the ownership rules, which you will see in the next quests.

## Mission

Two questions to check you have the idea.
