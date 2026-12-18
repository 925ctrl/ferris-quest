---
title: "map, filter y collect"
summary: "Transformar y filtrar listas encadenando iteradores."
zone: 4
order: 8
xp: 70
exercises: [adapter-quiz, adapter-order, adapter-shopping]
---

Hasta ahora, para crear una lista nueva a partir de otra escribías siempre lo mismo: un `Vec` vacío, un `for`, un `if` y un `push`. Los iteradores tienen métodos que hacen ese trabajo en una cadena que se lee de izquierda a derecha.

## Closures en dos líneas

Estos métodos reciben una **closure**: una función pequeña sin nombre, escrita entre barras verticales. Ya viste una con `Option::map`.

```rust
fn main() {
    let double = |n: u32| n * 2;
    println!("{}", double(21)); // 42
}
```

`|n: u32| n * 2` significa "recibe `n` y devuelve `n * 2`". Casi siempre Rust deduce el tipo y basta con `|n| n * 2`. Las verás a fondo en el Río Funcional; por ahora, con esto es suficiente.

## `map`: transformar cada elemento

`map` aplica la closure a cada elemento y da un iterador con los resultados. Para guardarlos en un `Vec` se termina con `collect()`:

```rust
fn main() {
    let prices = vec![4, 9, 2];
    let with_tax: Vec<u32> = prices.iter().map(|p| p + 1).collect();
    println!("{with_tax:?}"); // [5, 10, 3]
}
```

`collect()` puede crear varios tipos de colección, así que necesita saber cuál quieres: por eso `let with_tax: Vec<u32>`.

## `filter`: quedarse con algunos

`filter` deja pasar solo los elementos para los que la closure devuelve `true`:

```rust
fn main() {
    let prices = vec![4, 9, 2, 12];
    let cheap: Vec<&u32> = prices.iter().filter(|p| **p < 5).collect();
    println!("{cheap:?}"); // [4, 2]
}
```

Los dos asteriscos se deben a que `iter()` da `&u32` y `filter` presta cada elemento otra vez, así que la closure recibe un `&&u32`. Es un detalle molesto; lo habitual es desempaquetarlo en el patrón y olvidarse:

```rust
fn main() {
    let prices = vec![4, 9, 2, 12];
    let cheap: Vec<u32> = prices.iter().filter(|&&p| p < 5).copied().collect();
    println!("{cheap:?}"); // [4, 2]
}
```

`copied()` convierte cada `&u32` en un `u32`, así que el resultado es un `Vec<u32>` normal.

## Encadenar

Lo bueno llega al encadenar. Cada paso es perezoso: no se recorre nada hasta el `collect` (o el `sum`, o el `for`) del final, y entonces cada elemento pasa por toda la cadena de una vez:

```rust
fn main() {
    let note = "pera, ,UVA,  kiwi ";
    let items: Vec<String> = note
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .collect();
    println!("{items:?}"); // ["pera", "uva", "kiwi"]
}
```

Léelo como una receta: parte por comas, limpia cada trozo, quita los vacíos, pásalos a minúsculas y guárdalos. Comparado con el bucle equivalente, cada paso dice qué hace, no cómo.

## Más que vectores

`collect` también construye un `String` a partir de `char`, o un `HashMap` a partir de parejas:

```rust
use std::collections::HashMap;

fn main() {
    let shout: String = "hola".chars().map(|c| c.to_ascii_uppercase()).collect();
    println!("{shout}"); // HOLA

    let stock: HashMap<&str, u32> = vec![("pan", 3), ("miel", 1)].into_iter().collect();
    println!("{:?}", stock.get("pan")); // Some(3)
}
```

Y no hace falta coleccionar: `filter` seguido de `count`, o `map` seguido de `sum`, dan el resultado sin crear ninguna lista.

```rust
fn main() {
    let prices = vec![4, 9, 2, 12];
    let expensive = prices.iter().filter(|&&p| p > 5).count();
    let doubled: u32 = prices.iter().map(|p| p * 2).sum();
    println!("{expensive} caros, {doubled} si costaran el doble");
}
```

## Misión

Una pregunta, unas líneas que ordenar y una lista de la compra que limpiar.
