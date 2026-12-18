---
title: "Channels"
summary: "Threads that communicate by sending each other messages with mpsc::channel."
zone: 9
order: 3
xp: 70
exercises: [chan-quiz, chan-order, chan-scouts]
---

There is a famous saying in the concurrency world: *"do not communicate by sharing memory; share memory by communicating"*. Instead of several threads touching the same data, each one works with its own and **they send each other messages**. In Rust, messages travel through **channels**.

## A channel: a sender and a receiver

`std::sync::mpsc::channel()` creates a channel and returns two ends: the **sender** (`Sender`, usually called `tx`) and the **receiver** (`Receiver`, `rx`). What goes in through `tx` comes out through `rx`, in the same order:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        tx.send(String::from("enemies to the north!")).unwrap();
    });

    let message = rx.recv().unwrap();
    println!("the king receives: {message}");
}
```

- `tx.send(value)` sends. It returns `Err` if the receiver no longer exists (nobody is listening).
- `rx.recv()` **waits** until something arrives. It returns `Err` when nothing more can arrive: all the senders are gone.

`mpsc` stands for *multiple producer, single consumer*: many senders, a single receiver.

## Sending is giving away

`send` **moves** the value into the channel. Afterwards, the thread that sent it no longer has it. That is exactly what makes channels safe: a piece of data has only one owner at a time, first the sender and then the receiver.

```rust compile_fail=E0382
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let order = String::from("close the bridge");
        tx.send(order).unwrap();
        println!("sent: {order}");
    });
    println!("{}", rx.recv().unwrap());
}
```

## The receiver as an iterator

The receiver can be walked with `for`: each turn waits for the next message, and the loop **ends when all the senders have been dropped**:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for tower in ["north", "south", "east"] {
            tx.send(format!("{tower} tower: all quiet")).unwrap();
        }
        // The closure ends here: `tx` is dropped and the channel closes.
    });

    for report in rx {
        println!("{report}");
    }
    println!("every tower has reported");
}
```

## Several senders

For several threads to send to the same receiver, you **clone** the sender, one per thread:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for scout in 1..=3 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(scout * 10).unwrap();
        });
    }
    drop(tx); // important!

    let mut reports: Vec<u32> = rx.iter().collect();
    reports.sort();
    println!("{reports:?}"); // [10, 20, 30]
}
```

Look at the `drop(tx)`. Each thread has its clone and drops it when it finishes, but the original `tx` is still alive in `main`. If you do not drop it, the receiver thinks something may still arrive and the `for` (or the `collect`) **waits forever**. It is the most typical mistake with channels.

Messages from several senders arrive in the order they were sent, which depends on which thread was faster. That is why here we sort them before printing.

## More ways to receive

- `rx.try_recv()` does not wait: if there is nothing, it returns an `Err` right away. It is for checking the mailbox without stopping.
- `rx.recv_timeout(duration)` waits at most that long.
- `mpsc::sync_channel(n)` creates a channel with room for `n` messages: if it fills up, `send` waits until the receiver takes some out. That way a fast sender does not fill up memory.

## Mission

A question, some lines to put in order and the castle scouts reporting through channels.
