---
title: "rustfmt y clippy"
summary: "Formato automático con cargo fmt y consejos de estilo con cargo clippy."
zone: 8
order: 9
xp: 70
exercises: [clippy-quiz, clippy-fill, clippy-tidy]
---

El compilador comprueba que tu código sea **correcto**. Pero hay más cosas que hacen bueno un código: que tenga el formato de siempre, que use las formas idiomáticas y que no haga trabajo de más. Para eso Rust trae dos ayudantes: **rustfmt** y **clippy**.

## rustfmt: el formato no se discute

```sh
cargo fmt
```

Reescribe todos los archivos del proyecto con el **formato oficial** de Rust: sangrías de 4 espacios, dónde van las llaves, cuándo partir una línea larga, el orden de los `use`... No cambia lo que hace el código, solo cómo se ve.

La gran ventaja es que nadie discute de estilo: todo el código Rust del mundo se ve parecido, y el tuyo también. Muchos editores lo ejecutan solos al guardar. En un proyecto en equipo se suele comprobar en CI:

```sh
cargo fmt --check    # falla si algún archivo no tiene el formato oficial
```

## clippy: un revisor que no se cansa

```sh
cargo clippy
```

Clippy es un conjunto de cientos de **lints**: comprobaciones que buscan errores comunes, código poco idiomático o lento. No sustituye al compilador; va después y te da consejos con explicación y, casi siempre, con la solución.

Mira esta función. Compila y funciona:

```rust
pub fn average(scores: &Vec<u32>) -> Option<f64> {
    if scores.len() == 0 {
        return None;
    }
    let mut total = 0;
    for i in 0..scores.len() {
        total = total + scores[i];
    }
    return Some(total as f64 / scores.len() as f64);
}
```

Pero clippy tiene varias cosas que decir:

| Lint | Qué dice |
| --- | --- |
| `ptr_arg` | `&Vec<u32>` como parámetro obliga a tener un `Vec`; `&[u32]` acepta también arrays y trozos. |
| `len_zero` | `scores.len() == 0` se dice `scores.is_empty()`. |
| `needless_range_loop` | Recorrer índices para leer `scores[i]` es más claro como `for score in scores`. |
| `assign_op_pattern` | `total = total + x` se escribe `total += x`. |
| `needless_return` | El `return` de la última línea sobra: la última expresión ya es lo que se devuelve. |

Con todos los consejos aplicados, y usando lo que ya sabes de iteradores:

```rust
pub fn average(scores: &[u32]) -> Option<f64> {
    if scores.is_empty() {
        return None;
    }
    let total: u32 = scores.iter().sum();
    Some(f64::from(total) / scores.len() as f64)
}
```

Más corta, más clara y más útil: ahora se puede llamar con `average(&[7, 9])` sin crear un `Vec`.

Lo mismo pasa con `&String`: como parámetro, `&str` es mejor, porque acepta tanto `&String` como un literal `"hola"`.

Algunos consejos de clippy se aplican solos:

```sh
cargo clippy --fix
```

## Callar un lint (con motivo)

A veces sabes lo que haces y el consejo no aplica. Puedes desactivar un lint para un elemento concreto con un atributo:

```rust
#[allow(clippy::too_many_arguments)]
pub fn spawn_monster(x: i32, y: i32, hp: u32, speed: u32, attack: u32, defense: u32, level: u32, boss: bool) -> String {
    format!("({x},{y}) hp={hp} spd={speed} atk={attack} def={defense} lvl={level} boss={boss}")
}
```

Mejor aún es `#[expect(...)]`: funciona igual, pero si un día el aviso desaparece (porque cambiaste el código), el compilador te avisa de que ya sobra. Así no se acumulan `allow` olvidados.

Los avisos del propio compilador funcionan igual: `#[allow(dead_code)]`, `#[expect(unused_variables)]`... En este curso todo el código se compila con `-D warnings`, que convierte cualquier aviso en error. Muchos proyectos hacen lo mismo en CI con clippy:

```sh
cargo clippy -- -D warnings
```

## Una rutina de taller

Antes de dar por terminado un cambio:

```sh
cargo fmt
cargo clippy
cargo test
```

Formato, consejos y tests. Si los tres están limpios, el código está listo para que otro lo lea.

## Misión

Una pregunta, unos huecos con las formas idiomáticas y un código antiguo que ordenar hasta que pase sus tests.
