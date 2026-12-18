---
title: "The Citadel Keeper"
summary: "Final boss: an executor with a virtual clock and an async mailbox that wakes whoever is waiting."
zone: 10
order: 10
xp: 200
boss: true
exercises: [boss-clock, boss-mailbox]
---

At the top of the Async Citadel, the Keeper handles a thousand matters at once without leaving her seat and without losing track of any of them. To hand you the badge, she asks you to build with your own hands the two pieces behind her magic: a clock that decides when each task wakes up and a mailbox that alerts whoever is waiting for a letter.

Both trials use only the standard library: this is what lies inside tokio, in small.

## Trial 1: the citadel clock

In the Citadel, time is not set by the sun but by the Keeper. Her clock is **virtual**: it only moves when the executor says so, so programs using it are fast and always give the same result. tokio's own tests use a similar trick to avoid really waiting.

- `Clock` is a shared clock that starts at 0. Inside it has an `Rc<Cell<u64>>`, so cloning it is cheap and every clone sees the same time.
- `clock.sleep(ticks)` creates a `Sleep` future with a deadline: the current time plus `ticks`. Its `poll` gives `Ready` when the clock reaches the deadline; otherwise, `Pending`.
- `run(clock, tasks)` is the executor. It works in rounds: in each round it polls every pending task **once**, in list order, and removes the ones that finish. If tasks are left after the round, the clock moves one tick. It returns the time when the last task finished.
- `timeout(clock, ticks, future)` is tokio's `timeout`, with the Keeper's clock: on every `poll` it tries the future first and then a `sleep(ticks)`. It gives `Some(value)` if the future finishes in time (also if it finishes right on the deadline tick) and `None` if the deadline wins. Remember what that means: the losing future is cancelled, and its later code never runs.

The Keeper's advice: `Vec::retain_mut` goes through the list and removes the elements for which the closure gives `false`, keeping the order. It is exactly what a round needs.

## Trial 2: the tower mailbox

Messengers leave letters in the tower mailbox, and the Keeper collects them without staring at the box: she sleeps until something arrives. Build that mailbox, a small tokio `mpsc` for a single thread.

- Senders and receiver share an `Rc<RefCell<Inner<T>>>` with three things: the letter queue, how many senders are left and the receiver's `Waker`, if it is waiting. `mailbox()` creates the box with one sender.
- `send(value)` puts the letter at the back of the queue and, if a waker is stored, **takes it out** (`take`) and wakes it. No `.await` is needed: the box has no limit.
- Cloning a `Sender` adds a sender. Dropping it subtracts one with an `impl Drop`, and if it was the last one, it wakes the receiver: it has to learn that no more letters will come.
- `recv().await` has three cases, in this order: if there are letters, it gives `Some(the oldest)`; otherwise, if no sender is left, it gives `None`; otherwise, it stores the context's waker and gives `Pending`.
- `pending()` says how many letters are waiting in the queue.

Watch the order in `recv`: even when no senders are left, the letters in the queue are delivered before giving `None`. And notice that nobody calls `wake` for no reason: the receiver is only woken when there is something new to look at.

Pass both trials to win the citadel badge.
