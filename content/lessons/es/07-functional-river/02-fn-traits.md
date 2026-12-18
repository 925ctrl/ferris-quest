---
title: "Fn, FnMut, FnOnce y move"
summary: "Recibir y devolver closures, y cómo capturan lo que usan."
zone: 7
order: 2
xp: 70
exercises: [fntrait-quiz, fntrait-fill, fntrait-tools]
---

Si una closure se puede guardar en una variable, también se puede pasar a una función o devolver desde ella. Para escribir esas firmas necesitas saber qué tipo tiene una closure. Respuesta corta: cada closure tiene su propio tipo, sin nombre, pero todas implementan alguno de estos tres traits.

## Los tres traits

Según lo que haga con lo que captura, una closure implementa:

- **`Fn`**: solo lee lo capturado. Se puede llamar cuantas veces quieras, incluso a la vez desde varios sitios.
- **`FnMut`**: modifica lo capturado. Se puede llamar muchas veces, pero necesita acceso exclusivo (por eso la variable era `mut`).
- **`FnOnce`**: consume lo capturado (lo mueve fuera). Solo se puede llamar **una** vez.

Toda closure `Fn` sirve donde se pide `FnMut`, y toda `FnMut` sirve donde se pide `FnOnce`. Rust elige solo el trait más flexible que permite tu código.

## Recibir closures

Se usan como trait bounds, con la forma `Fn(parámetros) -> retorno`:

```rust
fn apply<F: Fn(u32) -> u32>(f: F, x: u32) -> u32 {
    f(x)
}

fn repeat<F: FnMut()>(times: u32, mut f: F) {
    for _ in 0..times {
        f();
    }
}

fn main() {
    let bonus = 3;
    println!("{}", apply(|x| x + bonus, 10)); // 13

    let mut splashes = 0;
    repeat(4, || splashes += 1);
    println!("{splashes} chapuzones"); // 4 chapuzones
}
```

En `repeat` el parámetro es `mut f`, porque llamar a una `FnMut` la cambia. También vale la forma corta `f: impl Fn(u32) -> u32`.

Una función normal también encaja donde se pide una closure, si la firma coincide:

```rust
fn double(x: u32) -> u32 {
    x * 2
}

fn main() {
    let doubled: Vec<u32> = [1, 2, 3].into_iter().map(double).collect();
    println!("{doubled:?}"); // [2, 4, 6]
}
```

## `FnOnce`: solo una vez

```rust
fn run_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn main() {
    let message = String::from("el puente está roto");
    let deliver = || message;
    println!("{}", run_once(deliver));
}
```

`deliver` devuelve `message`, es decir, lo **mueve** fuera. Después ya no lo tiene, así que no podría llamarse otra vez. Por eso solo implementa `FnOnce`.

## `move`: capturar por valor

Por defecto, una closure captura de la forma más ligera posible: si solo lee, presta. `move` la obliga a quedarse con lo capturado (moverlo o copiarlo dentro). Es imprescindible cuando la closure va a vivir más que las variables que usa, por ejemplo al devolverla:

```rust compile_fail=E0373
fn make_adder(n: u32) -> impl Fn(u32) -> u32 {
    |x| x + n
}

fn main() {
    println!("{}", make_adder(5)(10));
}
```

`n` desaparece al terminar `make_adder`, pero la closure devuelta la sigue necesitando. El compilador sugiere justo la solución:

```rust
fn make_adder(n: u32) -> impl Fn(u32) -> u32 {
    move |x| x + n
}

fn main() {
    let add_five = make_adder(5);
    println!("{}", add_five(10)); // 15
    println!("{}", make_adder(1)(1)); // 2
}
```

Con `move`, la closure guarda su propia copia de `n`. Fíjate en el tipo de retorno: `impl Fn(u32) -> u32`, "algo que se puede llamar con un `u32` y da un `u32`". Lo verás mucho más con los hilos del Castillo de la Concurrencia, donde `move` es el pan de cada día.

## Misión

Una pregunta, un hueco y una caja de herramientas que fabrica funciones.
