---
title: "The Swamp Witch"
summary: "Final boss: a config reader with custom errors and a crossing that can fail."
zone: 5
order: 10
xp: 180
boss: true
exercises: [boss-expedition, boss-crossing]
---

In the heart of the swamp, in a hut standing on frog legs, lives the Swamp Witch. Nobody reaches the Trait Tower without crossing her waters, and she only lets through those who know how to fail gracefully: no panics, no errors silently swallowed and messages people can read.

## Trial 1: the expedition scroll

The expedition is described in a text with one line per entry, `key = value`:

```text
# expedition to the heart of the swamp
guide = Ferris
boats = 2
lanterns = 5
```

Write `parse_expedition(text)`, which returns an `Expedition` or a `ConfigError`:

- Empty lines and lines starting with `#` are ignored.
- A line without `=` gives `ConfigError::BadLine(n)`, where `n` is the line number counting from 1 (ignored lines count too).
- Keys and values have no spaces around them. The valid keys are `guide`, `boats` and `lanterns`; any other gives `ConfigError::UnknownKey(key)`.
- `boats` and `lanterns` are numbers: if they cannot be read, the `ParseIntError` turns into `ConfigError::BadNumber` with `From` and `?`.
- If any of the three keys is missing at the end, `ConfigError::Missing(key)`, checking in the order `guide`, `boats`, `lanterns`.

Also, implement `Display` for `ConfigError`:

- `BadLine(3)` → `line 3: expected key = value`
- `UnknownKey("cat")` → `unknown key: cat`
- `BadNumber(e)` → `bad number: ` followed by the message of `e`
- `Missing("boats")` → `missing key: boats`

The witch's hint: keep each value in an `Option` variable while you read, and at the end turn them into values with `ok_or(...)?`.

## Trial 2: the crossing

A route is a list of steps separated by commas: `"mud, rock, rest 4, water"`. Each step spends energy: `rock` 1, `mud` 3 and `water` 5. The `rest N` step **recovers** `N` energy. Write `cross(route, energy)`, which returns the energy left at the end, with `Box<dyn Error>` as the error:

- Steps have no spaces around them, and empty steps are ignored.
- An unknown terrain gives the text error `unknown terrain: <step>`.
- If `N` in `rest N` is not a number, the error from `parse`, passed on with `?`.
- If a step costs more energy than is left, an `Exhausted { step, needed, left }` error, where `step` is the step's position counting from 1 among the non-empty steps. It prints `exhausted at step <step>: needed <needed>, had <left>`.

And write `best_route(routes, energy)`: out of several routes, it returns `Some((position, energy left))` of the one that leaves the most energy, ignoring those that fail. On a tie the first one wins; if they all fail, `None`.

Beat both trials to earn the swamp badge.
