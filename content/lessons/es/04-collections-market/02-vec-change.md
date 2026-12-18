---
title: "Cambiar y recorrer un Vec"
summary: "pop, remove, insert, sort y bucles que leen o cambian cada elemento."
zone: 4
order: 2
xp: 60
exercises: [vec-change-quiz, vec-fill-iter-mut, vec-discount]
---

Un puesto de mercado cambia sin parar: llegan productos, se venden, se reordenan. `Vec` trae métodos para todo eso.

## Quitar y meter elementos

```rust
fn main() {
    let mut queue = vec!["Ana", "Luis", "Marta"];

    let last = queue.pop();
    println!("{last:?}"); // Some("Marta")

    let first = queue.remove(0);
    println!("{first}"); // Ana

    queue.insert(0, "Pablo");
    println!("{queue:?}"); // ["Pablo", "Luis"]

    println!("{}", queue.contains(&"Luis")); // true
}
```

- `pop()` saca el **último** elemento y lo devuelve en un `Option`: `None` si el vector estaba vacío.
- `remove(i)` saca el elemento de la posición `i` y mueve los siguientes una posición hacia delante. Si `i` no existe, hace panic.
- `insert(i, x)` mete `x` en la posición `i` y empuja los demás hacia atrás.
- `contains(&x)` dice si el vector tiene ese valor. Recibe una referencia.

## Ordenar

`sort()` ordena el vector de menor a mayor, y `reverse()` le da la vuelta:

```rust
fn main() {
    let mut prices = vec![7, 2, 9, 4];
    prices.sort();
    println!("{prices:?}"); // [2, 4, 7, 9]
    prices.reverse();
    println!("{prices:?}"); // [9, 7, 4, 2]
}
```

Los dos cambian el vector en su sitio, así que necesitan `mut`.

## Recorrer para leer

Para leer cada elemento sin quedarte con el vector, recorre una **referencia** al vector con `for`:

```rust
fn main() {
    let fruits = vec![String::from("melón"), String::from("piña")];
    for fruit in &fruits {
        println!("Se vende {fruit}");
    }
    println!("Siguen siendo {} frutas", fruits.len());
}
```

En cada vuelta, `fruit` es un `&String` prestado. Si escribieras `for fruit in fruits` (sin `&`), el bucle se quedaría con el vector y no podrías usarlo después.

## Recorrer para cambiar

Para cambiar cada elemento, recorre una **referencia mutable** con `&mut`. Dentro del bucle, `*` llega al valor de verdad:

```rust
fn main() {
    let mut prices = vec![10, 20, 30];
    for price in &mut prices {
        *price += 1;
    }
    println!("{prices:?}"); // [11, 21, 31]
}
```

`price` es un `&mut u32`: una referencia mutable al elemento, no una copia. Por eso `*price += 1` cambia el vector.

## No cambies un Vec mientras lo tienes prestado

Las reglas de borrowing protegen también a los vectores. Mientras tengas una referencia a un elemento, no puedes cambiar el vector:

```rust compile_fail=E0502
fn main() {
    let mut stock = vec![1, 2, 3];
    let first = &stock[0];
    stock.push(4);
    println!("{first}");
}
```

¿Por qué tan estricto? Cuando un `Vec` crece puede quedarse sin sitio, y entonces copia todos sus elementos a un trozo más grande del heap y libera el viejo. `first` apuntaría a memoria liberada. Rust lo impide antes de que pase.

## Misión

Una pregunta, un hueco y una rebaja para todo el puesto.
