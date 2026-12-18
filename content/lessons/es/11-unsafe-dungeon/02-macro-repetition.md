---
title: "Repeticiones"
summary: "Macros que aceptan cualquier cantidad de argumentos con $(...),* y cómo escribir tu propio vec!."
zone: 11
order: 2
xp: 80
exercises: [repeat-quiz, repeat-fill, macro-maps]
---

`println!` acepta uno, dos o veinte argumentos. `vec![1, 2, 3]` también. Con las reglas de la lección anterior tendrías que escribir una regla por cada cantidad. Las **repeticiones** resuelven eso: un patrón que encaja con "esto, tantas veces como haga falta".

## `$( ... ),*`

Así se escribe una versión propia de `vec!`:

```rust
macro_rules! bag {
    ( $( $item:expr ),* ) => {{
        #[allow(unused_mut)]
        let mut items = Vec::new();
        $(
            items.push($item);
        )*
        items
    }};
}

fn main() {
    let empty: Vec<u32> = bag![];
    let potions = bag!["vida", "maná", "fuerza"];
    println!("{empty:?} {potions:?}");
}
```

Hay dos repeticiones que trabajan juntas:

- En el patrón, `$( $item:expr ),*` significa "cero o más expresiones separadas por comas". Cada una se guarda en `$item`.
- En el resultado, `$( items.push($item); )*` repite ese código **una vez por cada `$item`** capturado.

Así que `bag!["vida", "maná", "fuerza"]` se expande a tres `push`. Y `bag![]` a ninguno: entonces `items` no necesitaría `mut`, y el compilador avisaría. `#[allow(unused_mut)]` apaga ese aviso solo para esa línea, algo muy habitual dentro de macros.

## Los tres repetidores

El símbolo del final dice cuántas veces puede aparecer:

| Repetidor | Significado |
| --- | --- |
| `*` | cero o más |
| `+` | una o más |
| `?` | cero o una (opcional) |

Entre el `)` y el repetidor va el **separador**, si lo hay: `$( ... ),*` separa con comas, `$( ... );*` con punto y coma, y `$( ... )*` sin nada.

Un truco muy común: aceptar una **coma final** opcional con `$(,)?`, igual que hace `vec![1, 2, 3,]`:

```rust
macro_rules! total {
    ( $( $n:expr ),+ $(,)? ) => {
        0 $( + $n )+
    };
}

fn main() {
    println!("{}", total!(1, 2, 3));
    println!("{}", total!(10, 20,));
}
```

Aquí `+` obliga a pasar al menos un número (`total!()` no compila), y `0 $( + $n )+` se expande a `0 + 1 + 2 + 3`.

## Varias variables en la misma repetición

Una repetición puede capturar varias cosas a la vez, siempre que en el resultado se repitan juntas. Por ejemplo, pares `clave => valor`:

```rust
use std::collections::HashMap;

macro_rules! prices {
    ( $( $item:literal => $coins:expr ),* $(,)? ) => {{
        let mut map = HashMap::new();
        $(
            map.insert($item, $coins);
        )*
        map
    }};
}

fn main() {
    let shop = prices! {
        "espada" => 30,
        "escudo" => 25,
    };
    println!("la espada cuesta {}", shop["espada"]);
}
```

`$item` y `$coins` se capturan el mismo número de veces, así que se pueden repetir juntos. Si mezclaras en una repetición variables que aparecen un número distinto de veces, el compilador te avisaría con `meta-variable repeats N times, but M repeats M times`.

## Generar items con repeticiones

Las repeticiones también sirven para crear definiciones. Esta macro crea una constante por cada nombre:

```rust
macro_rules! ranks {
    ( $( $name:ident = $value:expr ),* ) => {
        $(
            const $name: u32 = $value;
        )*
    };
}

ranks!(BRONZE = 1, SILVER = 2, GOLD = 3);

fn main() {
    println!("oro vale {}", GOLD * 100 + SILVER * 10 + BRONZE);
}
```

## Misión

Una pregunta sobre repetidores, unos huecos en una macro con repetición y tu propio `hashmap!` y `sum!`.
