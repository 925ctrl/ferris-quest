---
title: "The Workshop Master"
summary: "Final boss: a library neatly organized into modules and the workshop's version manager."
zone: 8
order: 10
xp: 200
boss: true
exercises: [boss-toolbox, boss-release]
---

At the back of the Cargo Workshop, among toolboxes and version labels, the Workshop Master is at work. She decides who is ready to cross to the Concurrency Castle, and she only lets through those who can build code **others** can use: well organized, with its rules protected and with versions that break nobody.

## Trial 1: the toolbox

The Master keeps parts in chests. Her `toolbox` library has two modules, and it offers its types with `pub use` so they are used as `toolbox::Part` and `toolbox::Chest`.

- In `parts`, a `Part` has a public name and a **private** weight. `Part::new(name, weight)` only accepts weights from 1 to 100; otherwise it gives `Err("bad weight: <weight>")`. `weight()` reads it.
- In `chests`, a `Chest` has a limit and its parts, both private. `Chest::new(limit)` starts empty; `load()` gives the total weight; `room()`, the space left; and `names()`, the names of its parts in order. `add(part)` stores the part if it fits, and if it does not fit it **gives it back** inside the `Err`, so the caller does not lose it.
- `pack(parts, limit)` distributes the parts in order: each one goes into the **first** chest where it fits and, if it fits in none, into a new chest. If a part weighs more than the limit, it gives `Err("too heavy: <name>")`.

The Master's advice: `pack` lives in `toolbox`, outside `chests`, so it cannot read a chest's limit. It has to ask through its public methods.

## Trial 2: the version manager

Every time the workshop publishes a version, it looks at the changes since the previous one and raises the number according to semver:

- `classify(commit)` reads messages like `"fix: loose nut"`, `"feat: new saw"` or `"breaking: new format"` and gives the kind of change (`Fix`, `Feature` or `Breaking`) and the message without the prefix. With any other prefix, `Err("unknown commit: <commit>")`.
- `bump(version, change)` raises the version. From `1.0.0` on: `Breaking` raises the major, `Feature` the minor and `Fix` the patch, resetting whatever is to the right to zero. Before `1.0.0`, everything goes down one step: `Breaking` raises the minor, and `Feature` and `Fix` raise the patch.
- `release(version, commits)` picks the **biggest** change of all, raises the version and writes the changelog: the line `## <new version>` and then one line `- [<fix|feat|breaking>] <message>` per commit, in order. With no commits, `Err("nothing to release")`; with an unknown commit, its error.

`Version` is shown as `1.4.2` thanks to `Display`, and `Change` is ordered from smallest to biggest (`Fix < Feature < Breaking`), so `max()` gives you the biggest change.

Beat both trials to earn the workshop badge.
