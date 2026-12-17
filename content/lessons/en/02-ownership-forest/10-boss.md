---
title: "The Forest Ent"
summary: "Final boss: a bag that grows through a reference and the last word of a sentence."
zone: 2
order: 10
xp: 160
boss: true
exercises: [boss-inventory, boss-last-word]
---

In the heart of the forest, an ancient Ent guards the path to the Struct Farm. It speaks slowly and only lets through those who understand who owns what. Its two trials use everything from this zone: `String`, `&str`, `&mut` and slices.

## Trial 1: the bag

Your bag is a `String` with the items separated by a comma and a space: `"espada, escudo"`. Write two functions:

- `add_item(bag, item)` takes the bag as a `&mut String` and adds the item. If the bag is empty, the item goes on its own; otherwise, it goes after `", "`.
- `count_items(bag)` borrows the bag as a `&str` and returns how many items it holds. An empty bag holds 0.

The Ent's hints: `is_empty()` tells you whether a text is empty, and a bag with items always has one comma fewer than items.

## Trial 2: the last word

Write `last_word(text)`, which returns the last word of a sentence as a slice of the text itself, without copying anything. If there are no spaces, the whole sentence is a single word.

It is like the first word, but the other way round: go through the text with `char_indices()` and remember where the word after each space begins. A space takes 1 byte, so the next word starts at `i + 1`.

Beat both trials to earn the forest badge.
