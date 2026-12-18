---
title: "The Grumpy Farmer"
summary: "Final boss: a barn with struct, enum, match, Option and Result."
zone: 3
order: 10
xp: 170
boss: true
exercises: [boss-barn, boss-orders]
---

At the edge of the farm lives the Grumpy Farmer. He lets nobody through to the Collections Market without first testing his barn and his orders. His two trials use everything from this zone: structs, methods, enums with data, `match`, `Option` and `Result`.

## Trial 1: the barn

The barn keeps three products, each in a `u32` field: `wheat`, `milk` and `eggs`. The `Product` enum says which one you mean. Write the `Barn` methods:

- `Barn::new()` creates an empty barn.
- `store(&mut self, product, amount)` adds that amount of the product.
- `count(&self, product)` says how much of that product there is.
- `take(&mut self, product, amount)` takes that amount out. If there is not enough, it touches nothing and returns `Err(BarnError::NotEnough)`; if there is, it returns `Ok` with what is left.

The farmer's hint: a private method that returns `&mut u32` for the right field depending on the `Product` saves you repeating the `match` in every method.

## Trial 2: the orders

Orders arrive as text, in Spanish because that is how the farmer writes: `"trigo 5"` (wheat), `"leche 2"` (milk), `"huevos 12"` (eggs). Write `parse_order(text)`, which returns `Some(Order)` if the text is valid and `None` if it is not:

- The first word is the product: `trigo`, `leche` or `huevos`.
- The second is the amount, a number greater than 0.
- Anything else (unknown product, an amount that is not a number, 0, a missing part) gives `None`.

`text.split_once(' ')` splits a text at the first space and returns `Option<(&str, &str)>`: perfect for a `let else`.

Beat both trials to earn the farm badge.
