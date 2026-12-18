---
title: "The Lord of the Castle"
summary: "Final boss: a census split across threads and an armory that serves orders with several workers."
zone: 9
order: 10
xp: 200
boss: true
exercises: [boss-census, boss-armory]
---

From the highest tower of the Concurrency Castle, the Lord of the Castle watches over hundreds of soldiers working at the same time without stepping on each other. To let you continue to the Async Citadel, he sets you two trials: splitting work across threads without losing a single piece of data, and serving orders with several workers without selling the same sword twice.

## Trial 1: the great census

The scribes have brought scrolls from every village. The Lord wants to know which words repeat the most, and he wants it fast.

- `word_frequencies(texts, workers)` splits the texts into `workers` consecutive pieces (size `len / workers` rounded up; 0 counts as 1). Each piece is processed on a thread of a `thread::scope`, which counts its words in **its own** `HashMap`, with no locks. At the end, the function merges the maps from all the threads.
- A word is a consecutive run of letters (`char::is_alphabetic`), and it is counted in lowercase: `"Long live the King! long"` has `long` twice, `live`, `the` and `king`.
- `top_words(frequencies, n)` gives the `n` most repeated words as `(word, times)`, from most to fewest times; on a tie, in alphabetical order.

The Lord's advice: having each thread work with its own data and merging everything at the end is faster than sharing a map with a `Mutex`, because nobody waits for anybody.

## Trial 2: the armory

The armory receives orders (`Order` with `id`, `item` and `quantity`) and has a stock of each weapon. `process(orders, stock, workers)` serves them with several workers:

- The orders wait in a shared queue, `Arc<Mutex<VecDeque<Order>>>`. Each worker (launched with `thread::spawn`; 0 workers counts as 1) takes an order, serves it and comes back for another, until the queue is empty.
- To serve an order, the worker locks the shared stock (`Arc<Mutex<HashMap<String, u32>>>`): if the weapon does not exist, it fails with `"unknown item: <item>"`; if there are not enough, with `"out of <item>"`; if there are, it subtracts them.
- Each worker sends the result of each order through a channel. The function collects all the results and returns a `Report` with the served `id`s (`done`, sorted) and the failed ones with their reason (`failed`, sorted by `id`), along with the stock that is left.

Careful: checking the stock and subtracting it must happen **under the same lock**. If you release it in between, two workers could both see one sword left and both sell it.

Beat both trials to earn the castle badge.
