---
title: "A worker pool"
summary: "A few threads sharing many tasks: channels, Arc<Mutex<Receiver>> and an orderly shutdown."
zone: 9
order: 9
xp: 80
exercises: [pool-quiz, pool-fill, pool-build]
---

Launching one thread per task works with ten tasks, but not with ten thousand: each thread costs memory and startup time, and having thousands at once overwhelms the processor. The usual answer is a **worker pool**: a few threads (the *workers*) that stay alive the whole time and share the tasks from a queue. Building one brings together almost everything you have seen in the castle.

## The key piece: sharing the receiver

Tasks travel through a channel. The problem is that a channel has a single receiver, and we want **several** workers to use it. You already know how to share something between threads and use it in turns: `Arc<Mutex<Receiver>>`. Each worker, when it is free, takes the lock, takes out **one** task, releases the lock and runs it.

And what is a task? Any closure that runs once and can be sent to another thread: `Box<dyn FnOnce() + Send + 'static>`. It goes in a `Box` because each closure has its own type, as you saw at the Functional River.

## A complete pool

```rust
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

type Job = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<JoinHandle<()>>,
    sender: Option<Sender<Job>>,
}

impl ThreadPool {
    fn new(size: usize) -> Self {
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size).map(|_| spawn_worker(Arc::clone(&receiver))).collect();
        ThreadPool { workers, sender: Some(sender) }
    }

    fn execute(&self, job: impl FnOnce() + Send + 'static) {
        if let Some(sender) = &self.sender {
            sender.send(Box::new(job)).unwrap();
        }
    }
}

fn spawn_worker(receiver: Arc<Mutex<Receiver<Job>>>) -> JoinHandle<()> {
    thread::spawn(move || loop {
        // The lock is released at the end of this line, before running the task.
        let message = receiver.lock().unwrap().recv();
        match message {
            Ok(job) => job(),
            Err(_) => break, // the channel closed: there will be no more tasks
        }
    })
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take()); // close the channel
        for worker in self.workers.drain(..) {
            worker.join().unwrap(); // wait for each worker to finish
        }
    }
}

fn main() {
    let (tx, rx) = mpsc::channel();
    {
        let pool = ThreadPool::new(3);
        for order in 1..=6 {
            let tx = tx.clone();
            pool.execute(move || tx.send(order * order).unwrap());
        }
    } // the pool's Drop runs here: it finishes every task and shuts down
    drop(tx);

    let mut results: Vec<u32> = rx.iter().collect();
    results.sort();
    println!("{results:?}"); // [1, 4, 9, 16, 25, 36]
}
```

Let's take it piece by piece.

### The workers

Each worker is a `loop` that asks for tasks. The line `let message = receiver.lock().unwrap().recv();` is delicate: the lock's guard is released **when the statement ends**, so the worker no longer holds the lock when it runs `job()`. If it ran the task with the lock held, the other workers could not take tasks out and the pool would work one task at a time.

### `execute`

It puts the closure in a `Box` and sends it. The bound `FnOnce() + Send + 'static` is exactly what `thread::spawn` asks for, and for the same reason: the task travels to another thread and can run at any moment.

### An orderly shutdown with `Drop`

When the pool is dropped, it has to finish properly: let the pending tasks finish and wait for the workers. The trick is the `sender`, kept in an `Option`:

1. `self.sender.take()` takes it out of the `Option` and `drop` releases it. No sender is left, so the channel closes.
2. Each worker finishes the tasks left in the queue; when the queue is empty, `recv()` returns `Err` and the worker leaves its `loop`.
3. `join` waits for each worker. `drain(..)` takes the handles out of the `Vec`, because `join` needs to own each one.

The `Option` is needed because in `drop` we only have `&mut self`, and you cannot move a field out of a reference; `take()` swaps it for `None` and gives us the value.

## How many workers?

For tasks that do computations, the usual choice is one per core. The standard library tells you how many there are:

```rust
use std::thread;

fn main() {
    let cores = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    println!("this computer can run {cores} threads at once");
}
```

In real projects people usually use a ready-made crate, like `rayon` (which spreads iterators across threads just by changing `iter()` to `par_iter()`) or `crossbeam`. But now you know what is inside.

## Mission

A question, a gap in the worker and your own pool, with a function that spreads computations across its workers.
