---
title: "Buscar y ordenar"
summary: "any, all, find, position, sort_by_key y dedup."
zone: 4
order: 9
xp: 70
exercises: [search-quiz, search-fill-any, search-ranking]
---

Última parada antes del jefe: hacer preguntas a una lista. ¿Hay algún producto caro? ¿Están todos frescos? ¿Dónde está la sandía? Los iteradores responden cada pregunta en una línea.

## `any` y `all`

`any` dice si **algún** elemento cumple la condición, y `all` si la cumplen **todos**:

```rust
fn main() {
    let prices = vec![4, 9, 2, 12];
    println!("{}", prices.iter().any(|&p| p > 10)); // true
    println!("{}", prices.iter().all(|&p| p > 1)); // true
    println!("{}", prices.iter().all(|&p| p < 10)); // false
}
```

Los dos paran en cuanto conocen la respuesta: `any` en el primer `true`, `all` en el primer `false`.

## `find` y `position`

`find` devuelve el **primer** elemento que cumple la condición, y `position` su posición. Los dos dan un `Option`, porque puede que ninguno la cumpla:

```rust
fn main() {
    let fruits = vec!["pera", "sandía", "uva", "sidra"];
    let first_s = fruits.iter().find(|f| f.starts_with('s'));
    println!("{first_s:?}"); // Some("sandía")

    let where_uva = fruits.iter().position(|&f| f == "uva");
    println!("{where_uva:?}"); // Some(2)

    let mango = fruits.iter().position(|&f| f == "mango");
    println!("{mango:?}"); // None
}
```

## Buscar en una lista de structs

Con structs se ve por qué esto es tan cómodo. La closure puede mirar cualquier campo:

```rust
#[derive(Debug)]
struct Item {
    name: String,
    price: u32,
}

fn main() {
    let stall = vec![
        Item { name: String::from("queso"), price: 8 },
        Item { name: String::from("pan"), price: 2 },
    ];
    if let Some(item) = stall.iter().find(|item| item.price < 5) {
        println!("Barato: {} a {}", item.name, item.price);
    }
}
```

## Ordenar por un campo

`sort()` sirve para números y textos, pero un struct no sabe ordenarse solo. `sort_by_key` ordena según lo que devuelva la closure para cada elemento:

```rust
#[derive(Debug)]
struct Item {
    name: String,
    price: u32,
}

fn main() {
    let mut stall = vec![
        Item { name: String::from("queso"), price: 8 },
        Item { name: String::from("pan"), price: 2 },
        Item { name: String::from("miel"), price: 5 },
    ];
    stall.sort_by_key(|item| item.price);
    for item in &stall {
        println!("{} {}", item.price, item.name);
    }
}
```

Para ordenar de mayor a menor, lo más sencillo es ordenar y después llamar a `reverse()`.

## Quitar repetidos

`dedup()` quita los elementos repetidos que están **seguidos**. Por eso se usa casi siempre después de `sort()`, que pone los iguales juntos:

```rust
fn main() {
    let mut sold = vec!["uva", "pan", "uva", "miel", "pan"];
    sold.sort();
    sold.dedup();
    println!("{sold:?}"); // ["miel", "pan", "uva"]
}
```

## Misión

Una pregunta, un hueco y la clasificación de los puestos del mercado.
