---
title: "Move, clone y Copy"
summary: "Qué pasa al asignar un valor a otra variable."
zone: 2
order: 4
xp: 60
exercises: [move-quiz, copy-quiz, move-fix-clone]
---

¿Qué pasa cuando asignas una variable a otra? Depende del tipo, y la regla 2 ("un solo dueño") lo explica todo.

## Move: el valor cambia de dueño

```rust compile_fail=E0382
fn main() {
    let sword = String::from("Espada de fuego");
    let hero_item = sword;
    println!("{sword}");
}
```

El error es `borrow of moved value: sword` ("préstamo de un valor movido"). Al escribir `let hero_item = sword;` el `String` **se mueve** (*move*): ahora su dueño es `hero_item` y `sword` ya no vale nada. Rust no te deja usarla.

¿Por qué? Recuerda que un `String` es un puntero a letras en el heap. Si Rust copiara solo el puntero y dejara las dos variables válidas, habría dos dueños de las mismas letras. Al salir del scope, las dos intentarían liberarlas: un error grave llamado *double free* (doble liberación). Moviendo el valor, solo `hero_item` las liberará.

```text
let hero_item = sword;

   sword (ya no válida)
       ✗
   hero_item ──────────► "Espada de fuego" (heap)
```

## clone: una copia de verdad

Si de verdad quieres dos `String` independientes, pide una copia con `.clone()`. Copia también las letras del heap, así que cada variable es dueña de las suyas:

```rust
fn main() {
    let sword = String::from("Espada de fuego");
    let copy = sword.clone();
    println!("{sword} y {copy}");
}
```

Clonar cuesta tiempo y memoria, por eso Rust nunca lo hace por ti: tiene que verse en el código.

## Copy: los tipos simples se copian

Con números no pasa nada de esto:

```rust
fn main() {
    let hp = 100;
    let saved_hp = hp;
    println!("{hp} y {saved_hp}");
}
```

Los tipos pequeños de tamaño fijo que viven enteros en el stack son **Copy**: al asignarlos se copian, porque copiarlos es tan barato como moverlos. Son Copy:

- todos los enteros (`i32`, `u8`, `usize`…) y decimales (`f64`…);
- `bool` y `char`;
- las tuplas y arrays formados solo por tipos Copy, como `(i32, bool)` o `[u8; 4]`.

`String` **no** es Copy, porque tiene datos en el heap.

## Misión

Dos preguntas y un código que usa un valor ya movido.
