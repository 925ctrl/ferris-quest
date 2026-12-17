---
title: "match a fondo"
summary: "Todos los casos cubiertos, el comodín _ y varios patrones por brazo."
zone: 3
order: 6
xp: 60
exercises: [match-quiz, match-fill-wildcard, match-egg-grade]
---

`match` compara un valor con una lista de **patrones**, de arriba abajo, y ejecuta el primer brazo que encaja. Es como un `if`/`else if` mucho más expresivo, y además es una **expresión**: devuelve un valor.

```rust
enum Coin {
    Copper,
    Silver,
    Gold,
}

fn value(coin: Coin) -> u32 {
    match coin {
        Coin::Copper => 1,
        Coin::Silver => 10,
        Coin::Gold => {
            println!("¡Una moneda de oro!");
            100
        }
    }
}

fn main() {
    let total = value(Coin::Copper) + value(Coin::Silver) + value(Coin::Gold);
    println!("Total: {total}");
}
```

Si un brazo necesita varias líneas, se usan llaves; su valor es la última expresión, sin `;`.

## Hay que cubrir todos los casos

`match` es **exhaustivo**: el compilador comprueba que cubres todas las posibilidades. Si te dejas una variante, no compila:

```rust compile_fail=E0004
enum Coin {
    Copper,
    Silver,
    Gold,
}

fn value(coin: Coin) -> u32 {
    match coin {
        Coin::Copper => 1,
        Coin::Silver => 10,
    }
}

fn main() {
    println!("{}", value(Coin::Gold));
}
```

Esto es una gran ayuda: si mañana añades una variante `Coin::Diamond`, el compilador te señala **cada** `match` que tienes que actualizar.

## El comodín `_`

Para números o textos no puedes listar todos los valores. El patrón `_` encaja con **cualquier cosa** y se pone al final, como un "en otro caso":

```rust
fn day_name(day: u32) -> &'static str {
    match day {
        1 => "lunes",
        2 => "martes",
        3 => "miércoles",
        _ => "otro día",
    }
}

fn main() {
    println!("{}", day_name(2));
    println!("{}", day_name(9));
}
```

(`&'static str` es un texto que vive durante todo el programa, como los textos entre comillas. Lo entenderás bien con los *lifetimes*; por ahora, léelo como "un texto fijo".)

## Varios patrones y rangos

Un brazo puede aceptar varios patrones separados por `|`, o un rango con `..=`:

```rust
fn describe(eggs: u32) -> &'static str {
    match eggs {
        0 => "ninguno",
        1 | 2 => "unos pocos",
        3..=11 => "bastantes",
        _ => "¡una docena o más!",
    }
}

fn main() {
    for eggs in [0, 2, 7, 15] {
        println!("{eggs}: {}", describe(eggs));
    }
}
```

## Condiciones extra: `if` en un brazo

Detrás de un patrón puedes poner `if condición` (un *match guard*). El brazo solo se elige si el patrón encaja **y** la condición es cierta:

```rust
fn weather(temp: i32) -> &'static str {
    match temp {
        t if t < 0 => "helada",
        t if t > 30 => "calor",
        _ => "templado",
    }
}

fn main() {
    println!("{}", weather(-5));
    println!("{}", weather(20));
}
```

El patrón `t` encaja con cualquier número y le da el nombre `t` para usarlo en la condición.

## Misión

Una pregunta, un comodín que falta y un clasificador de huevos por peso.
