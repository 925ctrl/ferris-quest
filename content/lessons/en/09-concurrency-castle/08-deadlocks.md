---
title: "Deadlocks"
summary: "When two threads wait for each other forever, and the rules to keep it from happening."
zone: 9
order: 8
xp: 80
exercises: [deadlock-quiz, deadlock-fill, vault-transfer]
---

Rust prevents *data races* at compile time: two threads touching the same data without order. But there is one concurrency bug the compiler **cannot** prevent: the **deadlock**. The program does not fail or panic; it simply stops forever. It has to be avoided with good habits, and this lesson gives them to you.

## Two threads, two locks

Imagine two treasure vaults, each with its own `Mutex`. One thread moves gold from A to B: it locks A and then B. Another moves it from B to A: it locks B and then A. If both start at the same time:

1. Thread 1 takes A.
2. Thread 2 takes B.
3. Thread 1 asks for B... which thread 2 holds. It waits.
4. Thread 2 asks for A... which thread 1 holds. It waits.

Neither releases its own because it is waiting for the other's. They will wait forever. This code can hang (that is why here it is only compiled, not run):

```rust no_run
use std::sync::Mutex;
use std::thread;

fn move_gold(from: &Mutex<u32>, to: &Mutex<u32>, amount: u32) {
    let mut a = from.lock().unwrap();
    let mut b = to.lock().unwrap(); // ← they can wait for each other forever here
    *a -= amount;
    *b += amount;
}

fn main() {
    let north = Mutex::new(1000);
    let south = Mutex::new(1000);
    thread::scope(|s| {
        s.spawn(|| for _ in 0..1000 { move_gold(&north, &south, 1) });
        s.spawn(|| for _ in 0..1000 { move_gold(&south, &north, 1) });
    });
    println!("{} {}", north.lock().unwrap(), south.lock().unwrap());
}
```

The worst thing about deadlocks is that they are **intermittent**: it depends on how the system splits time between the threads. It can work a thousand times and hang on the thousand and first.

## Rule 1: always the same order

The classic fix: decide a **fixed order** for the locks and have every thread follow it. If everyone asks for the lower-numbered lock first, there can never be a cycle of waits:

```rust
use std::sync::Mutex;
use std::thread;

fn move_gold(vaults: &[Mutex<u32>], from: usize, to: usize, amount: u32) {
    // Always lock the lower index first.
    let (first, second) = if from < to { (from, to) } else { (to, from) };
    let mut a = vaults[first].lock().unwrap();
    let mut b = vaults[second].lock().unwrap();
    let (src, dst) = if from < to { (&mut *a, &mut *b) } else { (&mut *b, &mut *a) };
    *src -= amount;
    *dst += amount;
}

fn main() {
    let vaults = [Mutex::new(1000), Mutex::new(1000)];
    thread::scope(|s| {
        s.spawn(|| for _ in 0..1000 { move_gold(&vaults, 0, 1, 1) });
        s.spawn(|| for _ in 0..1000 { move_gold(&vaults, 1, 0, 1) });
    });
    let total: u32 = vaults.iter().map(|v| *v.lock().unwrap()).sum();
    println!("total gold: {total}"); // always 2000
}
```

Now both threads compete for the **same** first lock. Whoever gets it also takes the second; the other one waits while holding nothing, so it blocks nobody.

## Rule 2: never the same lock twice

A thread that asks for a lock **it already holds** waits for itself. It happens by accident when a function holding the lock calls another one that asks for it too. If you need to lock again, release the guard first with `drop`:

```rust
use std::sync::Mutex;

fn main() {
    let gold = Mutex::new(10);

    let guard = gold.lock().unwrap();
    let before = *guard;
    drop(guard); // without this, the next lock() would never return

    *gold.lock().unwrap() += 5;
    println!("{before} → {}", gold.lock().unwrap());
}
```

What about a transfer from a vault to **itself**? With rule 1, `from` and `to` would be the same lock asked for twice. That is why that case has to be checked separately, before locking anything.

## Rule 3: short locks with no surprises

- Hold the guard for the **shortest** time possible: compute first, lock only to read or write.
- While holding a lock, do not call code you do not control (a closure you were given, a method from another module): it could ask for another lock and form a cycle.
- Do not wait for a channel message while holding a lock: whoever has to send it could be waiting for that lock.

## `try_lock`: trying without waiting

`try_lock()` tries to take the lock and, if it is busy, returns an `Err` right away instead of waiting. It is for doing something else in the meantime, or for giving up and retrying later:

```rust
use std::sync::Mutex;

fn main() {
    let armory = Mutex::new(3);
    let guard = armory.lock().unwrap();
    match armory.try_lock() {
        Ok(_) => println!("in"),
        Err(_) => println!("busy: I will try later"),
    }
    drop(guard);
    println!("now it works: {}", armory.try_lock().is_ok());
}
```

## Mission

A question, a lock that has to be released in time and the castle treasure vaults, with transfers that never hang.
