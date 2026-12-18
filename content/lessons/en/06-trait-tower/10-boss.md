---
title: "The Tower Keeper"
summary: "Final boss: a generic bag with trait bounds and a council of guards with dyn and lifetimes."
zone: 6
order: 10
xp: 200
boss: true
exercises: [boss-bag, boss-riddles]
---

At the top of the Trait Tower waits the Keeper, a bronze automaton that speaks in riddles. To go down towards the Functional River you must beat its two trials: a bag that accepts any object without knowing its type, and a council of guards who judge answers each in their own way.

## Trial 1: the bottomless bag (that does have a bottom)

The tower's objects implement the `Item` trait, with `name()`, `weight()` and `value()`. You already have two: `Sword` (weighs 5, worth `damage * 10`) and `Gem` (weighs 1, worth `carats * 50`). Write `Bag<T>`, a generic bag that only takes types implementing `Item`:

- `Bag::new(max_weight)` creates an empty bag with a maximum weight.
- `add(item)` puts the object in and returns `Ok(())`; if it would go over the maximum weight, it does not put it in and **gives it back** in `Err(item)`, so it is not lost.
- `total_weight()` and `total_value()` add up the weights and the values.
- `most_valuable()` gives `Some(&object)` with the highest value (the first on a tie) or `None`.
- `find(name)` gives `Some(&object)` with that name, or `None`.
- `names()` gives the names in alphabetical order.

The Keeper's hint: put the bound on the `impl`, `impl<T: Item> Bag<T>`, and keep the objects in a `Vec<T>`.

## Trial 2: the council of riddles

A riddle is written on one line: `"What has teeth but cannot bite? A comb"`. The question goes up to the `?` and the answer is what follows. Write `parse_riddle(line)`, which returns a `Riddle<'a>` with `question` and `answer` as pieces borrowed from the line, without the spaces around them (and without the `?`). If there is no `?`, or the question or the answer is empty, `None`.

Then three guards judge answers with the `Guardian` trait:

- `accepts(riddle, reply)` is a **default** method: it accepts if `reply`, without the spaces around it, is equal to the answer ignoring case.
- `Sphinx` is called `"Sphinx"` and uses the default method.
- `Owl` is called `"Owl"` and is strict: it only accepts the exact answer, letter by letter (without trimming spaces).
- `Troll` is called `"Troll"` and is generous: it accepts if the answer appears anywhere in `reply`, ignoring case.

Finally, `convinced(council, riddle, reply)` takes a council of mixed guards (`&[Box<dyn Guardian>]`) and returns the names of those who accept the answer, in order.

Beat both trials to earn the tower badge.
