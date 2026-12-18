---
title: "Más adaptadores"
summary: "zip, chain, take, skip, take_while, step_by, flat_map, windows y chunks."
zone: 7
order: 4
xp: 70
exercises: [adapt-quiz, adapt-fill, adapt-river]
---

En el Mercado conociste `map`, `filter`, `enumerate` y `rev`. Son **adaptadores**: reciben un iterador y dan otro. Hay muchos más, y combinarlos es como unir afluentes de un río. Aquí van los más útiles.

## Juntar: `zip` y `chain`

`zip` recorre dos iteradores a la vez y da parejas. Para cuando se acaba el más corto:

```rust
fn main() {
    let names = ["Ana", "Luis", "Eva"];
    let fish = [3, 5, 2];
    for (name, count) in names.iter().zip(fish.iter()) {
        println!("{name} pescó {count}");
    }
}
```

`chain` pone un iterador detrás de otro:

```rust
fn main() {
    let morning = [1, 2];
    let evening = [7, 8, 9];
    let all: Vec<u32> = morning.iter().chain(evening.iter()).copied().collect();
    println!("{all:?}"); // [1, 2, 7, 8, 9]
}
```

`copied()` convierte un iterador de `&u32` en uno de `u32`, copiando cada número. (Para tipos que no son `Copy` existe `cloned()`.)

## Recortar: `take`, `skip`, `take_while`, `skip_while`, `step_by`

```rust
fn main() {
    let first: Vec<u32> = (1..).skip(2).take(3).collect();
    println!("{first:?}"); // [3, 4, 5]

    let depths = [1, 2, 5, 3, 8];
    let shallow: Vec<&u32> = depths.iter().take_while(|&&d| d < 4).collect();
    let rest: Vec<&u32> = depths.iter().skip_while(|&&d| d < 4).collect();
    println!("{shallow:?} {rest:?}"); // [1, 2] [5, 3, 8]

    let marks: Vec<u32> = (0..20).step_by(5).collect();
    println!("{marks:?}"); // [0, 5, 10, 15]
}
```

- `take(n)` y `skip(n)` cuentan elementos. `(1..)` es un rango sin final: gracias a la pereza, solo se calculan los que se piden.
- `take_while` da elementos **mientras** se cumple la condición y para en el primero que no. Fíjate: el `3` no sale aunque sea menor que 4, porque el `5` ya cortó.
- `skip_while` hace lo contrario: salta mientras se cumple y da todo lo demás.
- `step_by(n)` da uno de cada `n`.

## Aplanar: `flat_map` y `flatten`

Cuando cada elemento produce varios, `flat_map` los pone todos en fila:

```rust
fn main() {
    let words = ["río", "luna"];
    let letters: Vec<char> = words.iter().flat_map(|w| w.chars()).collect();
    println!("{letters:?}"); // ['r', 'í', 'o', 'l', 'u', 'n', 'a']

    let nets = vec![vec![1, 2], vec![], vec![3]];
    let fish: Vec<u32> = nets.into_iter().flatten().collect();
    println!("{fish:?}"); // [1, 2, 3]
}
```

`flatten` es para cuando ya tienes elementos anidados (un `Vec` de `Vec`s). También aplana `Option`s: los `None` desaparecen y los `Some` se abren.

## Mirar en grupos: `windows` y `chunks`

Estos dos son métodos de los **slices**, no de los iteradores, pero dan iteradores:

```rust
fn main() {
    let depths = [3, 5, 4, 8, 9];
    let rises = depths.windows(2).filter(|w| w[1] > w[0]).count();
    println!("{rises} subidas"); // 3 subidas

    let catches = [1, 2, 3, 4, 5];
    let totals: Vec<u32> = catches.chunks(2).map(|c| c.iter().sum()).collect();
    println!("{totals:?}"); // [3, 7, 5]
}
```

- `windows(n)` da cada grupo de `n` elementos seguidos, solapados: `[3, 5]`, `[5, 4]`, `[4, 8]`, `[8, 9]`. Ideal para comparar cada elemento con el siguiente.
- `chunks(n)` parte el slice en trozos de `n` sin solaparse. El último puede ser más corto.

## Misión

Una pregunta, dos huecos y el cuaderno de bitácora del río.
