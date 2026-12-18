---
title: "HashMap"
summary: "Guardar valores por nombre: insert, get, remove y recorrer."
zone: 4
order: 5
xp: 60
exercises: [hashmap-quiz, hashmap-fill-get, hashmap-price-list]
---

Un `Vec` encuentra sus elementos por **posición**: el 0, el 1, el 2... Pero en el mercado preguntas "¿cuánto cuesta la sandía?", no "¿cuánto cuesta el producto número 7?". Para eso está `HashMap<K, V>`: guarda parejas **clave → valor** y encuentra un valor por su clave muy rápido.

A diferencia de `Vec`, `HashMap` no está disponible siempre: hay que traerlo con `use`.

```rust
use std::collections::HashMap;

fn main() {
    let mut prices = HashMap::new();
    prices.insert(String::from("sandía"), 6);
    prices.insert(String::from("limón"), 1);
    println!("{} productos", prices.len());
}
```

Todas las claves son del mismo tipo (aquí `String`) y todos los valores también (aquí un entero). Igual que con `Vec`, el primer `insert` le dice a Rust qué tipos son.

## Leer un valor

`get(&clave)` devuelve un `Option`, porque la clave puede no estar:

```rust
use std::collections::HashMap;

fn main() {
    let mut prices: HashMap<&str, u32> = HashMap::new();
    prices.insert("sandía", 6);

    match prices.get("sandía") {
        Some(price) => println!("La sandía cuesta {price}"),
        None => println!("No hay sandía"),
    }

    let kiwi = prices.get("kiwi").copied().unwrap_or(0);
    println!("El kiwi cuesta {kiwi}");
    println!("{}", prices.contains_key("limón")); // false
}
```

- `get` da un `Option<&u32>`: una referencia al valor, que sigue dentro del mapa.
- `copied()` convierte ese `Option<&u32>` en un `Option<u32>` copiando el número, y `unwrap_or(0)` da 0 si no estaba.
- `contains_key` solo responde sí o no.

## Insertar otra vez la misma clave

Cada clave aparece **una sola vez**. Si insertas una clave que ya existe, el valor nuevo reemplaza al viejo, e `insert` te devuelve el viejo:

```rust
use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    stock.insert("pera", 10);
    let old = stock.insert("pera", 4);
    println!("{old:?}"); // Some(10)
    println!("{:?}", stock.get("pera")); // Some(4)

    let gone = stock.remove("pera");
    println!("{gone:?} {}", stock.len()); // Some(4) 0
}
```

`remove(&clave)` saca la pareja y devuelve el valor en un `Option`.

## Recorrer un HashMap

Con `for` recorres las parejas como tuplas `(clave, valor)`:

```rust
use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    stock.insert("uva", 30);
    stock.insert("coco", 2);
    stock.insert("higo", 12);

    for (fruit, amount) in &stock {
        println!("{fruit}: {amount}");
    }
}
```

Importante: **el orden no está garantizado**. Un `HashMap` organiza las claves a su manera para encontrarlas rápido, y el orden puede cambiar de una ejecución a otra. Si necesitas un orden, copia las claves a un `Vec` y ordénalo.

## Ownership en un HashMap

Igual que un `Vec`, el mapa es dueño de lo que guarda. Si insertas un `String`, se mueve dentro:

```rust compile_fail=E0382
use std::collections::HashMap;

fn main() {
    let mut owners = HashMap::new();
    let name = String::from("Rosa");
    owners.insert(name, 3);
    println!("{name}");
}
```

## Misión

Una pregunta, un hueco y la lista de precios del puesto.
