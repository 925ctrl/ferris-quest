---
title: "Medir antes de optimizar"
summary: "Compilar en release, medir con Instant y black_box, benchmarks y profilers, y por qué el algoritmo importa más que los trucos."
zone: 12
order: 1
xp: 80
exercises: [measure-quiz, measure-fill, perf-dedup]
---

Bienvenido a la Cumbre Senior, la última zona del mapa. Ya sabes escribir Rust que funciona; aquí aprenderás a escribir Rust que **dura**: rápido cuando hace falta, con APIs que da gusto usar y con una arquitectura que aguanta cambios. Empezamos por el rendimiento, y la primera regla del rendimiento es: **no adivines, mide**.

## Debug y release

`cargo run` y `cargo test` compilan en modo **debug**: rápido de compilar, fácil de depurar y lento de ejecutar (sin optimizaciones, con comprobaciones de overflow). Para medir rendimiento siempre se usa **release**:

```text
cargo run --release
cargo build --release   # el binario queda en target/release/
```

La diferencia suele ser de 10 a 100 veces. Medir en debug y concluir que "Rust es lento" es el error más común de quien empieza. En `Cargo.toml` puedes ajustar el perfil release, por ejemplo con `lto = true` o `codegen-units = 1`, que tardan más en compilar y a veces ganan un poco más.

## Medir con `Instant`

Para una medida rápida, `std::time::Instant` da la hora de un reloj que solo avanza:

```rust
use std::hint::black_box;
use std::time::Instant;

fn sum_of_squares(n: u64) -> u64 {
    (1..=n).map(|x| x * x).sum()
}

fn main() {
    let start = Instant::now();
    let mut total = 0;
    for _ in 0..100 {
        total += sum_of_squares(black_box(1_000));
    }
    let elapsed = start.elapsed();
    println!("total {total} en {elapsed:?}");
}
```

- `start.elapsed()` da un `Duration`, que se imprime con unidades (`1.2ms`).
- Repite la operación muchas veces: una sola ejecución es demasiado corta y ruidosa para medirla.
- `std::hint::black_box` le dice al compilador "no sé qué hay aquí dentro". Sin él, en release, el optimizador podría calcular `sum_of_squares(1_000)` al compilar o incluso borrar el bucle, y medirías **nada**.

## Benchmarks de verdad

`Instant` sirve para hacerse una idea. Para comparar dos versiones de una función con rigor, la comunidad usa crates como **criterion** o **divan**: calientan la caché, repiten miles de veces, calculan la variación y te dicen si un cambio es una mejora real o ruido. Se ponen en la carpeta `benches/` y se ejecutan con `cargo bench`.

Y cuando no sabes **dónde** se va el tiempo, se usa un **profiler**: `perf` en Linux, Instruments en macOS, o `cargo flamegraph`, que dibuja un gráfico donde las funciones más anchas son las que más tiempo gastan. Casi siempre el culpable es una sola función, y casi nunca es la que imaginabas.

## El algoritmo primero

Antes de pensar en trucos, mira el **orden de complejidad**. Buscar repetidos comparando cada elemento con todos los demás es O(n²); con un `HashSet` es O(n):

```rust
use std::collections::HashSet;

fn has_duplicates_slow(values: &[u32]) -> bool {
    for i in 0..values.len() {
        for j in (i + 1)..values.len() {
            if values[i] == values[j] {
                return true;
            }
        }
    }
    false
}

fn has_duplicates(values: &[u32]) -> bool {
    let mut seen = HashSet::new();
    values.iter().any(|v| !seen.insert(v))
}

fn main() {
    let values: Vec<u32> = (0..2_000).collect();
    println!("{} {}", has_duplicates_slow(&values), has_duplicates(&values));
}
```

`HashSet::insert` devuelve `false` si el valor ya estaba, y `any` para en cuanto encuentra uno. Con 2 000 valores la versión lenta hace unos dos millones de comparaciones; con dos millones de valores haría dos **billones**, y la rápida, dos millones de inserciones. Ninguna micro-optimización compensa un algoritmo peor.

## La lista del sentido común

Cuando ya has medido y sabes qué parte es lenta:

1. ¿Puedo usar un algoritmo o una estructura mejor (`HashMap`, `BTreeMap`, ordenar una vez y buscar con `binary_search`)?
2. ¿Estoy haciendo trabajo de más: clones, `collect` intermedios, recalcular lo mismo en un bucle?
3. ¿Estoy pidiendo memoria de más? (La próxima lección va de eso.)
4. Solo entonces: trucos de bajo nivel, `unsafe`, SIMD, paralelismo con threads.

Y después de cada cambio, **vuelve a medir**. Un cambio que no mejora la medida se deshace, porque el código más simple siempre gana el empate.

## Misión

Una pregunta sobre cómo medir, unos huecos con `Instant` y `black_box`, y tres funciones que tienen que aguantar 200 000 valores sin despeinarse.
