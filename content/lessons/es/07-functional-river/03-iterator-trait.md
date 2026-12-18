---
title: "El trait Iterator"
summary: "Cómo funciona un iterador por dentro y cómo crear los tuyos."
zone: 7
order: 3
xp: 70
exercises: [itrait-quiz, itrait-order, itrait-fib]
---

En el Mercado usaste iteradores sin preguntar de dónde salían. Con lo que aprendiste en la Torre de los Traits ya puedes mirar dentro: un iterador es cualquier tipo que implementa el trait `Iterator`.

## El trait, de cerca

Simplificado, el trait de la biblioteca estándar es así:

```rust
pub trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;
}
```

- `type Item` es un **tipo asociado**, como el `Output` de `Add`: cada iterador dice qué tipo de elementos da.
- `next` es el único método obligatorio. Da `Some(elemento)` mientras quedan y `None` cuando se acaban. Recibe `&mut self` porque tiene que recordar por dónde va.

Todo lo demás, `map`, `filter`, `sum`, `count`, `collect` y decenas más, son **métodos por defecto** construidos sobre `next`. Implementas uno y recibes todos.

## Tu propio iterador

Una cuenta atrás que da `n, n-1, ..., 1`:

```rust
struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        Some(self.n + 1)
    }
}

fn main() {
    for x in (Countdown { n: 3 }) {
        println!("{x}...");
    }
    println!("¡Al agua!");
}
```

Un `for` funciona con cualquier `Iterator`: llama a `next` en cada vuelta y para con el primer `None`. Los paréntesis alrededor de `Countdown { n: 3 }` evitan que Rust confunda sus llaves con las del bucle.

## Todos los adaptadores, gratis

Como `Countdown` implementa `Iterator`, ya tiene todos los métodos que conoces:

```rust
struct Countdown {
    n: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        Some(self.n + 1)
    }
}

fn main() {
    let odd_sum: u32 = Countdown { n: 10 }.filter(|x| x % 2 == 1).sum();
    println!("{odd_sum}"); // 25

    let doubled: Vec<u32> = Countdown { n: 4 }.map(|x| x * 2).collect();
    println!("{doubled:?}"); // [8, 6, 4, 2]
}
```

## Iteradores infinitos

Nada obliga a que `next` devuelva `None` algún día. Un iterador puede no acabar nunca; quien lo usa decide cuántos elementos tomar, por ejemplo con `take(n)`:

```rust
struct Ripples {
    size: u32,
}

impl Iterator for Ripples {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let current = self.size;
        self.size *= 2;
        Some(current)
    }
}

fn main() {
    let first: Vec<u32> = Ripples { size: 1 }.take(5).collect();
    println!("{first:?}"); // [1, 2, 4, 8, 16]
}
```

Como los iteradores son **perezosos**, esto no se queda colgado: `take(5)` solo pide cinco elementos y no llama más veces a `next`.

## `iter`, `iter_mut`, `into_iter`

Las colecciones no son iteradores, pero saben crear uno. Recuerda del Mercado:

- `v.iter()` da `&T`: presta cada elemento.
- `v.iter_mut()` da `&mut T`: presta cada elemento para cambiarlo.
- `v.into_iter()` da `T`: consume la colección y entrega cada elemento.

`for x in v` usa `into_iter()` por debajo, y `for x in &v` usa `iter()`.

## Misión

Una pregunta, unas líneas desordenadas y dos iteradores propios, uno de ellos sin fin.
