---
title: "Trocear y limpiar texto"
summary: "trim, split, lines, to_lowercase, replace y parse."
zone: 4
order: 4
xp: 60
exercises: [text-quiz, text-fill-split, text-receipt]
---

En el mercado llegan listas de la compra escritas a mano, con espacios de más, mayúsculas sueltas y renglones. Antes de usar un texto casi siempre hay que **limpiarlo** y **trocearlo**. Estos métodos funcionan igual en `String` y en `&str`.

## Limpiar

```rust
fn main() {
    let raw = "   Tomate Cherry  ";
    let clean = raw.trim();
    println!("[{clean}]"); // [Tomate Cherry]
    println!("{}", clean.to_lowercase()); // tomate cherry
    println!("{}", clean.to_uppercase()); // TOMATE CHERRY
    println!("{}", clean.replace(" ", "-")); // Tomate-Cherry
}
```

- `trim()` quita los espacios (y saltos de línea) del principio y del final. Devuelve un `&str` que apunta dentro del original: no copia nada.
- `to_lowercase()`, `to_uppercase()` y `replace(a, b)` crean un `String` nuevo, porque el resultado puede tener otro tamaño.

## Comprobar

```rust
fn main() {
    let item = "manzana roja";
    println!("{}", item.starts_with("manz")); // true
    println!("{}", item.ends_with("verde")); // false
    println!("{}", item.contains("na ro")); // true
    println!("{}", "".is_empty()); // true
}
```

## Trocear

`split(separador)` parte el texto en trozos cada vez que encuentra el separador. Da los trozos uno a uno, así que se recorre con `for`:

```rust
fn main() {
    let list = "pan,leche,huevos";
    for item in list.split(',') {
        println!("- {item}");
    }
}
```

Dos variantes muy útiles:

- `split_whitespace()` parte por cualquier cantidad de espacios, y se salta los vacíos.
- `lines()` parte por saltos de línea.

```rust
fn main() {
    let note = "2 peras\n  5   ciruelas  \n1 sandía";
    for line in note.lines() {
        let mut words = line.split_whitespace();
        let amount = words.next();
        let fruit = words.next();
        println!("{amount:?} {fruit:?}");
    }
}
```

`next()` va sacando los trozos de uno en uno, y devuelve `None` cuando ya no quedan. Fíjate en que `split_whitespace` ignoró los espacios sobrantes de la segunda línea.

## De texto a número

Ya viste en la Granja que `parse` convierte un texto en número y devuelve un `Result`, porque el texto puede no ser un número. Combinado con `trim` y `split`, ya puedes leer datos de verdad:

```rust
fn main() {
    let prices = "4, 7 ,x, 2";
    let mut total = 0;
    for piece in prices.split(',') {
        match piece.trim().parse::<u32>() {
            Ok(n) => total += n,
            Err(_) => println!("Ignoro '{}'", piece.trim()),
        }
    }
    println!("Total: {total}");
}
```

Sin el `trim()`, `" 7 "` no sería un número válido: `parse` no admite espacios.

## Misión

Una pregunta, un hueco y el total de una nota de compra.
