---
title: "Several futures at once"
summary: "join to wait for several things together and a mini executor that shares one thread among many tasks."
zone: 10
order: 4
xp: 80
exercises: [join-quiz, join-fill, executor-tasks]
---

Until now, each `.await` waited for the previous thing to finish. But the whole point of async is **waiting for several things at once**. In this lesson you will do it in two ways: combining futures with `join` and sharing a single thread among many tasks with a mini executor. No extra threads.

## A helper: giving up the turn

To see the sharing we need tasks that stop halfway. `yield_now` (like the one from the previous lesson) returns `Pending` once, waking itself, and next time gives `Ready`: it is the way of saying "I will carry on later, let someone else go".

```rust
use std::future::poll_fn;
use std::task::Poll;

fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;
    poll_fn(move |cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
}

fn main() {
    let _pause = yield_now();
}
```

## `join`: polling two futures in turns

`join` combines two futures into one that finishes when **both** have finished. Its `poll` polls each one that has not finished yet, and keeps the results:

```rust
use std::cell::RefCell;
use std::future::poll_fn;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn join2<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let mut a = pin!(a);
    let mut b = pin!(b);
    let mut ra = None;
    let mut rb = None;
    poll_fn(|cx| {
        if ra.is_none() {
            if let Poll::Ready(v) = a.as_mut().poll(cx) {
                ra = Some(v);
            }
        }
        if rb.is_none() {
            if let Poll::Ready(v) = b.as_mut().poll(cx) {
                rb = Some(v);
            }
        }
        match (ra.take(), rb.take()) {
            (Some(x), Some(y)) => Poll::Ready((x, y)),
            (x, y) => {
                ra = x;
                rb = y;
                Poll::Pending
            }
        }
    })
    .await
}

async fn patrol(name: &str, log: &RefCell<Vec<String>>) -> usize {
    for round in 1..=2 {
        log.borrow_mut().push(format!("{name}{round}"));
        yield_now().await;
    }
    name.len()
}

fn main() {
    let log = RefCell::new(Vec::new());
    let (a, b) = block_on(join2(patrol("north", &log), patrol("south", &log)));
    println!("{:?}", log.borrow()); // ["north1", "south1", "north2", "south2"]
    println!("{a} {b}"); // 5 5
}

fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;
    poll_fn(move |cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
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

The two patrols **interleave**: `north1`, `south1`, `north2`, `south2`. Each one moves forward to its `yield_now().await`, gives up its turn, and `join2` moves to the other. All on a single thread: that is **concurrency** without parallelism. If instead of `yield_now` these were one-second network waits each, the total would be one second, not two.

Notice that the log is a `RefCell`, not a `Mutex`: there are no threads, so there is no need.

Executors like tokio come with a ready-made `join!`, for any number of futures.

## A mini task executor

`join` is useful when you know in advance how many futures there are. A **task executor** goes further: you give it tasks whenever you want (`spawn`) and it keeps moving all of them forward. The simplest version is a queue:

```rust
use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::poll_fn;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

type Task = Pin<Box<dyn Future<Output = ()>>>;

struct Executor {
    queue: VecDeque<Task>,
}

impl Executor {
    fn spawn(&mut self, task: impl Future<Output = ()> + 'static) {
        self.queue.push_back(Box::pin(task));
    }

    fn run(&mut self) {
        let mut cx = Context::from_waker(Waker::noop());
        while let Some(mut task) = self.queue.pop_front() {
            if task.as_mut().poll(&mut cx).is_pending() {
                self.queue.push_back(task); // back of the queue: someone else's turn
            }
        }
    }
}

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut executor = Executor { queue: VecDeque::new() };
    for guard in ["Ana", "Leo", "Mia"] {
        let log = Rc::clone(&log);
        executor.spawn(async move {
            log.borrow_mut().push(format!("{guard} enters"));
            yield_now().await;
            log.borrow_mut().push(format!("{guard} leaves"));
        });
    }
    executor.run();
    println!("{:?}", log.borrow());
}

fn yield_now() -> impl Future<Output = ()> {
    let mut yielded = false;
    poll_fn(move |cx| {
        if yielded {
            Poll::Ready(())
        } else {
            yielded = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
}
```

It prints the three entries and then the three exits: each task moves forward to its pause and goes to the back of the queue. Tasks are stored as `Pin<Box<dyn Future<Output = ()>>>` because each `async` has its own type, and the `'static` on `spawn` ensures they do not borrow anything that could disappear while they wait in the queue (that is why we share the log with `Rc` and `move`).

This executor is very simplified: it polls every pending task again even if nobody woke it. A real one only puts back in the queue the tasks whose waker was called, and sleeps when none is ready. But the core idea is this: **a queue of tasks and a loop that polls them**.

## Mission

A question, a gap in the executor and your own task executor with a `join_all` to wait for a whole list of futures.
