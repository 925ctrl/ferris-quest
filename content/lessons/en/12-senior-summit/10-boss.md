---
title: "The Summit Keeper"
summary: "The course's final boss: a fast LRU cache and a ledger that is never left halfway."
zone: 12
order: 10
xp: 300
boss: true
exercises: [boss-lru, boss-ledger]
---

At the top of the mountain, above the clouds, the last keeper awaits. She casts no spells and raises no walls: she asks questions. Is your code fast because you measured it or because you hope so? Do your types prevent mistakes or just document them? Can it fail halfway? To crown the summit, she sets two trials that bring together everything you have learned.

## Trial 1: the keeper's memory

The keeper remembers the latest visitors, but her memory has a limit: when it fills up, she forgets the one she saw longest ago. It is an **LRU cache** (*least recently used*), one of the most used structures in servers, databases and browsers.

- `LruCache::new(capacity)` creates an empty cache (the capacity is at least 1).
- `put(key, value)` stores the entry. If the key was already there, it updates its value. If it is new and the cache is full, it first **evicts** the entry that has gone unused the longest and returns it as `Some((key, value))`.
- `get(&key)` gives the value, and **counts as a use**: that entry becomes the most recent. That is why it needs `&mut self`.
- Updating a key with `put` also counts as a use.

The hard part is speed. The obvious approach, finding the oldest entry by walking all of them, works with ten entries and crawls with ten thousand. The keeper will test your cache with capacity 10,000 and 200,000 operations.

The keeper's advice: a counter that goes up with each use gives every entry its "moment". A `HashMap` finds a key's value instantly, and a `BTreeMap` ordered by moment always knows which one is oldest: its first entry, which `pop_first` takes out. Keep the two in agreement on every operation.

## Trial 2: the ledger

The mountain folk keep their coins in the keeper's ledger. And the keeper has a sacred rule: **an operation is done entirely or not at all**. A transfer that fails halfway, with the money already taken out of one account and never reaching the other, is unforgivable.

- The types are already designed with what you saw at the summit: `Cents` and `AccountId` are newtypes (nobody will mistake an account number for an amount), each operation is a `Command` variant and each failure, a `LedgerError` one.
- `execute(command)` validates and applies the command and records it in the history. If anything fails, it returns the error and the ledger is left **exactly** as it was: neither balances nor history change.
- The rules: opening an account that already exists is `AlreadyExists`; using one that does not exist, `UnknownAccount`; moving 0 coins, `ZeroAmount`; taking out more than there is, `Insufficient` (with the balance and what was needed, so the message can be useful); transferring to the same account, `SameAccount`; closing an account with money in it, `NotEmpty`.
- `replay(commands)` rebuilds a ledger from scratch by applying a list of commands. Given a ledger's history, it must produce an identical one. If a command fails, it gives its position and the error.

That last piece is a widely used architecture idea (*event sourcing*): if the history is the source of truth, you can rebuild the state whenever you want, audit every change or reproduce a bug step by step.

The keeper's advice: validate **everything** before writing **anything**. If each command first checks and only modifies at the end, the sacred rule holds on its own.

Pass both trials to earn the last badge and crown the Senior Summit. From up here you can see the whole path you have walked, from that first `println!` in the Starter Village. Congratulations: you speak Rust now.
