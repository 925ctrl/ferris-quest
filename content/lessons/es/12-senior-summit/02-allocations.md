---
title: "Menos allocations"
summary: "Pedir memoria cuesta: with_capacity, reutilizar buffers, recibir &str y Cow para copiar solo cuando hace falta."
zone: 12
order: 2
xp: 80
exercises: [alloc-quiz, cow-fill, cow-escape]
---

Cada vez que creas un `String`, un `Vec` o un `Box`, el programa pide memoria al *allocator* del sistema, y cuando se suelta, la devuelve. Es rápido, pero no gratis: en un bucle que se ejecuta millones de veces, las **allocations** suelen ser lo primero que aparece en el profiler. Esta lección va de pedir menos memoria sin hacer el código más difícil.

## `with_capacity`: pedir una vez

Un `Vec` vacío no tiene memoria. Cuando lo llenas, cada vez que se queda sin sitio pide un bloque **el doble** de grande y copia todo. Si sabes de antemano cuántos elementos va a tener, pídelo de una vez:

```rust
fn squares(n: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(i * i);
    }
    out
}

fn main() {
    let v = squares(1_000);
    println!("len {} · capacity {}", v.len(), v.capacity());
}
```

Con `with_capacity(1_000)` hay **una** allocation en vez de once. `String::with_capacity` funciona igual. Y si usas iteradores, `collect` ya lo hace solo cuando el iterador sabe su tamaño: `(0..n).map(|i| i * i).collect::<Vec<_>>()` también pide la memoria una vez.

## Reutilizar buffers

Si un bucle crea un `String` o un `Vec` nuevo en cada vuelta, puedes crear uno fuera y **vaciarlo** con `clear()`, que conserva la memoria:

```rust
use std::fmt::Write;

fn main() {
    let mut line = String::new();
    for level in 1..=3 {
        line.clear();
        write!(line, "nivel {level}: ").unwrap();
        for _ in 0..level {
            line.push('*');
        }
        println!("{line}");
    }
}
```

`write!` sobre un `String` (con el trait `std::fmt::Write`) escribe con formato **dentro** del buffer, en vez de crear un `String` nuevo como hace `format!`.

## Recibe `&str`, no `String`

Una función que solo lee un texto debe recibir `&str`, no `String` (ni `&String`). Igual con `&[T]` en vez de `Vec<T>`:

```rust
fn is_shout(text: &str) -> bool {
    text.chars().any(char::is_alphabetic) && text == text.to_uppercase()
}

fn main() {
    let owned = String::from("AL ATAQUE");
    println!("{} {}", is_shout(&owned), is_shout("hola"));
}
```

Si recibiera `String`, quien la llama con un literal tendría que crear un `String` (una allocation) solo para eso, y quien tiene un `String` tendría que clonarlo o perderlo. Con `&str` sirven los dos sin copiar nada. La regla general: **pide prestado lo que solo vas a leer; toma la propiedad solo de lo que vas a guardar.**

## `Cow`: copiar solo si hace falta

A veces una función casi nunca necesita modificar su entrada, pero a veces sí. Devolver siempre un `String` obliga a copiar también en el caso fácil. `std::borrow::Cow` (*clone on write*) representa "o un préstamo, o un valor propio":

```rust
use std::borrow::Cow;

fn normalize_spaces(text: &str) -> Cow<'_, str> {
    if text.contains('\t') {
        Cow::Owned(text.replace('\t', " "))
    } else {
        Cow::Borrowed(text)
    }
}

fn main() {
    for text in ["sin tabuladores", "con\ttabulador"] {
        match normalize_spaces(text) {
            Cow::Borrowed(s) => println!("prestado: {s}"),
            Cow::Owned(s) => println!("copiado: {s}"),
        }
    }
}
```

- `Cow<'_, str>` es `Cow::Borrowed(&str)` o `Cow::Owned(String)`.
- En el caso común (sin tabuladores) no se pide memoria: se devuelve el mismo texto prestado.
- `Cow` implementa `Deref`, así que se usa como un `&str` normal: `normalize_spaces(t).len()`. Y `into_owned()` te da un `String` cuando lo necesitas.

## Otras pistas rápidas

- `clone()` en un bucle caliente merece una segunda mirada: ¿bastaría con una referencia?
- `iter()` encadenado sin `collect` intermedios: cada `collect` es una allocation.
- `Box<str>` y `Box<[T]>` ocupan menos que `String` y `Vec<T>` cuando el contenido ya no va a crecer (no guardan la capacidad).
- `Rc<str>` o `Arc<str>` para un texto que se comparte mucho y no cambia: clonarlos solo suma un contador.

Ninguna de estas es obligatoria. Aplícalas donde el profiler te diga que importan, y deja el resto con el código más claro.

## Misión

Una pregunta sobre parámetros, unos huecos con `Cow` y una función que escapa HTML copiando solo cuando hace falta.
