---
title: "Closures"
summary: "Funciones sin nombre que se guardan en variables y capturan su entorno."
zone: 7
order: 1
xp: 60
exercises: [clos-quiz, clos-fill, clos-catch]
---

Bienvenido al Río Funcional. Aquí el agua fluye de un sitio a otro transformándose por el camino, como los datos en una cadena de iteradores. Y la pieza que hace girar los molinos del río es la **closure**.

Ya las usaste en el Mercado: `map(|n| n * 2)`, `filter(|&p| p > 3)`. Ahora toca entenderlas a fondo.

## Una función que cabe en una variable

Una closure es una función sin nombre. Se escribe con los parámetros entre barras verticales, y se puede guardar en una variable y llamar después:

```rust
fn main() {
    let double = |x: u32| x * 2;
    let add = |a: u32, b: u32| -> u32 { a + b };
    let greet = || println!("¡Hola desde el río!");

    println!("{}", double(4)); // 8
    println!("{}", add(2, 3)); // 5
    greet();
}
```

- `|x: u32| x * 2`: un parámetro y una sola expresión, sin llaves.
- `|a: u32, b: u32| -> u32 { a + b }`: la forma completa, con tipos y llaves.
- `|| ...`: sin parámetros.

## Tipos deducidos (una sola vez)

Normalmente no hace falta escribir los tipos: Rust los deduce del uso. Pero una vez deducidos, quedan fijos:

```rust compile_fail=E0308
fn main() {
    let echo = |x| x;
    let a = echo(String::from("croac"));
    let b = echo(5);
    println!("{a} {b}");
}
```

La primera llamada fija que `x` es un `String`, así que la segunda, con un número, no encaja. Una closure no es genérica: tiene **un** tipo concreto para cada parámetro.

## Lo que las hace especiales: capturan su entorno

Una función normal (`fn`) solo ve sus parámetros. Una closure puede usar las variables que hay a su alrededor:

```rust
fn main() {
    let limit = 10;
    let too_big = |x: u32| x > limit;
    println!("{} {}", too_big(12), too_big(3)); // true false
}
```

`too_big` usa `limit` sin recibirlo como parámetro: lo **captura**. Con una `fn` no se puede:

```rust compile_fail=E0434
fn main() {
    let limit = 10;
    fn too_big(x: u32) -> bool {
        x > limit
    }
    println!("{}", too_big(12));
}
```

Por eso las closures encajan tan bien con los iteradores: el filtro puede depender de algo que solo se sabe al ejecutar.

```rust
fn main() {
    let catches = vec![3, 12, 7, 15, 1];
    let limit = 5;
    let big = catches.iter().filter(|&&c| c > limit).count();
    println!("{big} peces grandes"); // 3 peces grandes
}
```

## Capturar para cambiar

Una closure también puede **modificar** lo que captura. Entonces la variable de la closure tiene que ser `mut`, porque llamarla cambia algo:

```rust
fn main() {
    let mut fish = 0;
    let mut catch = |n: u32| fish += n;
    catch(2);
    catch(3);
    println!("{fish} peces"); // 5 peces
}
```

Mientras `catch` pueda usarse, tiene prestado `fish` de forma mutable, y las reglas del préstamo siguen vigentes: no podrías imprimir `fish` entre dos llamadas a `catch`. Después de la última llamada, el préstamo termina y `fish` vuelve a estar libre.

Una closure que cambia lo capturado también sirve dentro de un `map`, por ejemplo para llevar un total acumulado:

```rust
fn main() {
    let mut total = 0;
    let running: Vec<u32> = [2, 5, 1]
        .iter()
        .map(|x| {
            total += x;
            total
        })
        .collect();
    println!("{running:?}"); // [2, 7, 8]
}
```

## Misión

Una pregunta, un hueco y la libreta de pesca del río.
