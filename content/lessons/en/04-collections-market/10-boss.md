---
title: "The Relentless Merchant"
summary: "Final boss: a market with HashMap, Vec, text and iterators."
zone: 4
order: 10
xp: 180
boss: true
exercises: [boss-market, boss-report]
---

The biggest stall in the market is run by the Relentless Merchant. Nobody crosses to the Error Swamp without first keeping her books: an inventory that never loses a single pear and a daily report without a single mistake. Her two trials use everything from this zone: `Vec`, `String`, `HashMap`, the `entry` API and iterators.

## Trial 1: the inventory

The market keeps its stock in a `HashMap<String, u32>`: product → units. Write the `Market` methods:

- `Market::new()` creates a market with no stock.
- `restock(&mut self, item, amount)` adds units of the product, whether it exists or not.
- `stock(&self, item)` says how many units there are; 0 if the product never existed.
- `sell(&mut self, item, amount)` sells and returns `Ok` with what is left. If the product never existed, `Err(SellError::Unknown)`; if there are not enough, `Err(SellError::NotEnough(how many there are))` without touching anything.
- `sold_out(&self)` returns the products with 0 units, in alphabetical order.

The merchant's hint: `get_mut(&key)` is like `get`, but returns `Option<&mut V>`, so you can change the value without looking it up twice.

## Trial 2: the daily report

Sales are written down in a text log, one per line, with product names in Spanish because that is how the merchant writes: `"Uva 3"` (grapes), `"pan 2"` (bread). Write `daily_report(log)`, which returns a `Vec<(String, u32)>` with the total units of each product:

- The name ignores case and spaces: `"Uva 3"` and `"  uva   4"` are the same product, `"uva"`.
- A valid line has **exactly** two words, and the second one is a number. The rest are ignored.
- The report is sorted alphabetically by product. Remember that the order of a `HashMap` is not guaranteed.

And write `best_seller(report)`, which returns the name of the product with the most units. On a tie, the first one in the report wins, which is the first in alphabetical order. An empty report gives `None`.

Beat both trials to earn the market badge.
