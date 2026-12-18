---
title: "Architecture: the core and the edges"
summary: "Separating logic from the outside world with traits: ports, adapters, generics or dyn, and tests with fake doubles."
zone: 12
order: 7
xp: 80
exercises: [ports-quiz, ports-fill, ports-signup]
---

A small program can mix everything in `main`. One that grows and lives for years needs **architecture**: a way of organizing itself so that changing one part does not break the others. The most useful idea, and the one that fits Rust best, is to separate the **core** (your program's rules) from the **edges** (the database, the network, the clock, the disk).

## The problem

Look at this function:

```rust no_run
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn daily_reward(player: &str) -> u32 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    let last = fs::read_to_string(format!("{player}.last")).unwrap_or_default();
    let last: u64 = last.trim().parse().unwrap_or(0);
    if now - last >= 86_400 {
        fs::write(format!("{player}.last"), now.to_string()).unwrap();
        100
    } else {
        0
    }
}

fn main() {
    println!("{}", daily_reward("ferris"));
}
```

The rule is simple ("100 coins if a day has passed"), but it is tangled up with the system clock and with files. How do you test that it works with "exactly one day has passed"? You would have to wait a day or touch real files. And if tomorrow the data goes to a database, the rule has to be rewritten.

## Ports: what the core needs, as traits

The solution is for the core to **declare what it needs** with traits, without knowing who provides it. Those traits are called **ports**:

```rust
use std::collections::HashMap;

/// What the core needs to know the time.
trait Clock {
    fn now(&self) -> u64;
}

/// What the core needs to remember claims.
trait ClaimStore {
    fn last_claim(&self, player: &str) -> Option<u64>;
    fn save_claim(&mut self, player: &str, at: u64);
}

const DAY: u64 = 86_400;

/// The rule, with no files and no system clock in sight.
fn daily_reward(player: &str, clock: &impl Clock, store: &mut impl ClaimStore) -> u32 {
    let now = clock.now();
    let ready = store.last_claim(player).is_none_or(|last| now - last >= DAY);
    if ready {
        store.save_claim(player, now);
        100
    } else {
        0
    }
}

// Adapters for the tests: a clock we control and a store in memory.
struct FixedClock(u64);

impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

impl ClaimStore for HashMap<String, u64> {
    fn last_claim(&self, player: &str) -> Option<u64> {
        self.get(player).copied()
    }

    fn save_claim(&mut self, player: &str, at: u64) {
        self.insert(player.to_string(), at);
    }
}

fn main() {
    let mut store = HashMap::new();
    assert_eq!(daily_reward("ferris", &FixedClock(1_000), &mut store), 100);
    assert_eq!(daily_reward("ferris", &FixedClock(1_000 + DAY - 1), &mut store), 0);
    assert_eq!(daily_reward("ferris", &FixedClock(1_000 + DAY), &mut store), 100);
    println!("the rule works in all three cases");
}
```

Now the rule is tested in microseconds, at whatever time you want. The implementations of the ports are called **adapters**: here, a fixed clock and a `HashMap`; in production, a real clock (`SystemTime`) and an adapter that stores in files or in a database. The core does not change.

This has many names (hexagonal architecture, *ports and adapters*, *clean architecture*), but the idea is one: **dependencies point towards the core**. The core imports nothing from the outside world; the outside world implements the core's traits.

## Generics or `dyn`

There are two ways of receiving a port, and you know both from the Trait Tower:

- **Generics** (`impl Clock` or `<C: Clock>`): no runtime cost, the compiler generates one version per type. This is the usual choice.
- **`dyn Trait`** (`&dyn Clock`, `Box<dyn Clock>`): a single version, with a small indirection. Useful when you choose the adapter at startup (from configuration) or keep different adapters in the same collection.

A service that holds its ports is usually a generic struct:

```rust
trait Notifier {
    fn notify(&mut self, message: &str);
}

struct Guild<N: Notifier> {
    members: Vec<String>,
    notifier: N,
}

impl<N: Notifier> Guild<N> {
    fn join(&mut self, name: &str) {
        self.members.push(name.to_string());
        self.notifier.notify(&format!("{name} joined the guild"));
    }
}

struct Recorder(Vec<String>);

impl Notifier for Recorder {
    fn notify(&mut self, message: &str) {
        self.0.push(message.to_string());
    }
}

fn main() {
    let mut guild = Guild { members: Vec::new(), notifier: Recorder(Vec::new()) };
    guild.join("Ferris");
    assert_eq!(guild.notifier.0, ["Ferris joined the guild"]);
    println!("{} member(s)", guild.members.len());
}
```

`Recorder` is a **test double**: a fake adapter that writes down what it receives, so the test can check what would have been notified without actually sending anything.

## Functional core, imperative shell

An even simpler form of the same idea: make the core **pure functions**, which take data and return data (or decisions), and leave input and output in a thin layer outside. The reward function could be `fn reward(now: u64, last: Option<u64>) -> u32`, with no traits, and `main` takes care of reading the clock and the file. Pure functions are the easiest to test and to understand. Use traits when the core needs to **talk** to the outside in the middle of its work.

## Do not overdo it

A trait with a single implementation "just in case" is complexity with no benefit. Create a port when there is a reason: **testing without the real world** (clock, network, disk, randomness) or really **switching providers**. A 100-line script does not need hexagonal architecture.

## Mission

A question about the direction of dependencies, a few gaps in a clock port and an adventurer signup service with its test doubles.
