---
title: "Option"
summary: "Un valor que puede estar o no estar, sin null."
zone: 3
order: 7
xp: 70
exercises: [option-quiz, option-fill-some, option-find-animal]
---

Muchos lenguajes tienen un valor especial, `null`, que significa "aquí no hay nada". Su inventor lo llamó "el error de los mil millones de dólares": cualquier variable podría ser `null`, y si se te olvida comprobarlo, el programa se cae.

Rust **no tiene null**. En su lugar, la biblioteca estándar trae un enum:

```rust
pub enum Option<T> {
    None,
    Some(T),
}
```

- `Some(valor)`: hay un valor.
- `None`: no hay nada.

La `<T>` significa "de cualquier tipo": `Option<u32>` es "quizá un `u32`", `Option<String>` es "quizá un `String`". (Lo verás a fondo con los genéricos.) `Option`, `Some` y `None` están siempre disponibles, sin escribir `Option::`.

```rust
fn find_carrots(day: u32) -> Option<u32> {
    if day % 2 == 0 {
        Some(day * 3)
    } else {
        None
    }
}

fn main() {
    println!("{:?}", find_carrots(4));
    println!("{:?}", find_carrots(5));
}
```

## No puedes usarlo como si fuera el valor

Un `Option<u32>` **no es** un `u32`. El compilador no te deja sumarlo directamente, así que no se te puede olvidar el caso `None`:

```rust compile_fail=E0369
fn main() {
    let eggs: Option<u32> = Some(4);
    let total = eggs + 2;
    println!("{total}");
}
```

## Sacar el valor con `match`

La forma completa es un `match`, que te obliga a decidir qué hacer en los dos casos:

```rust
fn describe(eggs: Option<u32>) -> String {
    match eggs {
        Some(n) => format!("Hay {n} huevos"),
        None => String::from("El nido está vacío"),
    }
}

fn main() {
    println!("{}", describe(Some(6)));
    println!("{}", describe(None));
}
```

## Métodos útiles

`Option` trae muchos métodos para no escribir `match` cada vez:

```rust
fn main() {
    let some: Option<u32> = Some(5);
    let none: Option<u32> = None;

    println!("{}", some.is_some()); // true
    println!("{}", none.is_none()); // true
    println!("{}", some.unwrap_or(0)); // 5
    println!("{}", none.unwrap_or(0)); // 0
    println!("{:?}", some.map(|n| n * 2)); // Some(10)
}
```

- `unwrap_or(x)` da el valor de dentro, o `x` si es `None`.
- `map(|n| ...)` transforma el valor de dentro si existe y deja `None` como está. Lo que va entre `|` es una *closure*, una función pequeña sin nombre; las verás en el Río Funcional.

También existe `unwrap()`, que saca el valor o **detiene el programa con un panic** si es `None`:

```rust should_panic
fn main() {
    let none: Option<u32> = None;
    println!("{}", none.unwrap());
}
```

Úsalo solo cuando estés seguro de que hay valor, o en pruebas rápidas.

## Misión

Una pregunta, un hueco y una búsqueda de animales que puede no encontrar nada.
