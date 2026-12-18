---
title: "The River Ferryman"
summary: "Final boss: rules made of boxed closures and a ferry that is an iterator with a shared log."
zone: 7
order: 10
xp: 200
boss: true
exercises: [boss-rules, boss-ferry]
---

At the last bend of the Functional River, the Ferryman waits by his ferry. He only takes to the Cargo Workshop those who show they master the current: functions kept as data, hand-made iterators and shared data that changes without breaking a single rule.

## Trial 1: the cargo rules

The Ferryman decides which loads go on the ferry with a list of named rules. Each rule is a closure that takes the weight and says whether it holds. Since each closure has its own type, they are kept in boxes: `Box<dyn Fn(u32) -> bool>`.

Write:

- `Rules::new()`, with no rules.
- `add(name, rule)`, which stores the rule with its name. The parameter is `rule: impl Fn(u32) -> bool + 'static`: the `'static` asks for the closure to own everything it captures (write them with `move`), because it is kept to be used later.
- `broken(weight)`, the names of the rules that do **not** hold, in the order they were added.
- `passes(weight)`, whether all of them hold.
- `at_most(limit)` and `at_least(limit)`, which **return** closures ready to use as rules.
- `load(rules, cargo)`, which splits the loads into `(accepted, rejected)`, in order.

The Ferryman's hint: with `Box::new(rule)` you turn the closure into the box the `Vec` stores.

## Trial 2: the tireless ferry

The ferry goes from stop to stop and, when it reaches the end, turns around: with the stops `["Mill", "Bridge", "Lake"]` it visits `Mill, Bridge, Lake, Bridge, Mill, Bridge...` and never stops. Implement `Iterator` for `Ferry`:

- Each `next()` gives the name of the current stop and moves on to the next one, turning around at the ends.
- With a single stop, the ferry always stays there. With no stops, `next()` gives `None`.
- Each arrival is written down in a shared log, `Rc<RefCell<Vec<String>>>`, which several ferries can use at once.

Write `Ferry::new(stops, log)`, which starts at the first stop and keeps another owner of the log, and `visits(log, stop)`, which counts how many times a stop appears in the log.

Beat both trials to earn the river badge.
