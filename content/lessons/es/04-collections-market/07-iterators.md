---
title: "Iteradores"
summary: "iter, next, sum, count, max, enumerate y rev."
zone: 4
order: 7
xp: 60
exercises: [iter-quiz, iter-fill-enumerate, iter-stats]
---

Llevas toda la zona usando `for` para recorrer vectores, textos y mapas. Detrás de cada `for` hay un **iterador**: un valor que va dando elementos de uno en uno hasta que se acaban.

## `iter` y `next`

`iter()` crea un iterador que presta cada elemento. Su método fundamental es `next()`, que da el siguiente elemento en un `Option`: `Some(elemento)` mientras quedan, y `None` cuando se acaban.

```rust
fn main() {
    let stalls = vec!["fruta", "pan", "queso"];
    let mut it = stalls.iter();
    println!("{:?}", it.next()); // Some("fruta")
    println!("{:?}", it.next()); // Some("pan")
    println!("{:?}", it.next()); // Some("queso")
    println!("{:?}", it.next()); // None
}
```

El iterador tiene que ser `mut` porque recuerda por dónde va. Un `for` hace exactamente esto: llama a `next()` en cada vuelta y para cuando recibe `None`. Ya lo usaste sin saberlo con `split_whitespace().next()`.

Hay tres formas de sacar un iterador de un `Vec`, según qué quieras hacer con los elementos:

- `iter()` los **presta** (`&T`). Es lo que hace `for x in &v`.
- `iter_mut()` los presta para **cambiarlos** (`&mut T`). Es lo que hace `for x in &mut v`.
- `into_iter()` se **queda** con ellos (`T`), y el vector deja de existir. Es lo que hace `for x in v`.

## Consumir un iterador

Muchos métodos recorren el iterador entero y te dan un resultado. Te ahorran escribir el bucle:

```rust
fn main() {
    let prices = vec![4, 9, 2, 7];
    let total: u32 = prices.iter().sum();
    println!("Total: {total}"); // 22
    println!("Cuántos: {}", prices.iter().count()); // 4
    println!("Máximo: {:?}", prices.iter().max()); // Some(9)
    println!("Mínimo: {:?}", prices.iter().min()); // Some(2)
}
```

- `sum()` suma todo. Necesita saber de qué tipo es el resultado, por eso `let total: u32`.
- `count()` cuenta los elementos.
- `max()` y `min()` devuelven un `Option`, porque un iterador vacío no tiene máximo.

## Numerar con `enumerate`

`enumerate()` convierte cada elemento en una pareja `(posición, elemento)`. Es perfecto cuando necesitas saber en qué vuelta vas:

```rust
fn main() {
    let queue = vec!["Ana", "Luis", "Marta"];
    for (i, name) in queue.iter().enumerate() {
        println!("{}. {name}", i + 1);
    }
}
```

## Al revés con `rev`

`rev()` recorre al revés. Funciona con vectores y también con rangos:

```rust
fn main() {
    let offers = vec!["miel", "nueces", "higos"];
    for offer in offers.iter().rev() {
        println!("{offer}");
    }
    for n in (1..=3).rev() {
        println!("{n}...");
    }
}
```

## Los iteradores son perezosos

Un iterador **no hace nada** hasta que algo le pide elementos: un `for`, `next()`, `sum()`... Crear `prices.iter()` y no usarlo no recorre nada. Por eso puedes encadenar pasos sin coste: el trabajo solo ocurre al final, cuando alguien consume el iterador. En la próxima lección lo aprovecharás para transformar listas enteras en una línea.

## Misión

Una pregunta, un hueco y las estadísticas de un día de ventas.
