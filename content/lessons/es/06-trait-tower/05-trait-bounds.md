---
title: "Traits como parámetros"
summary: "impl Trait, T: Trait, varios bounds, where y devolver impl Trait."
zone: 6
order: 5
xp: 70
exercises: [bound-quiz, bound-fill, bound-loads]
---

Ya sabes definir traits e implementarlos. Ahora viene lo útil: escribir funciones que acepten **cualquier tipo que implemente un trait**. Juntas lo de los dos primeros pisos: genéricos con trait bounds, pero con tus propios traits.

## `impl Trait` en un parámetro

```rust
trait Describe {
    fn describe(&self) -> String;
}

struct Wizard {
    name: String,
}

struct Potion {
    color: String,
}

impl Describe for Wizard {
    fn describe(&self) -> String {
        format!("el mago {}", self.name)
    }
}

impl Describe for Potion {
    fn describe(&self) -> String {
        format!("una poción {}", self.color)
    }
}

fn announce(item: &impl Describe) {
    println!("¡Atención! Llega {}", item.describe());
}

fn main() {
    announce(&Wizard { name: String::from("Merlín") });
    announce(&Potion { color: String::from("roja") });
}
```

`item: &impl Describe` se lee "una referencia a algo, de cualquier tipo, que implemente `Describe`". Dentro de la función solo puedes usar lo que promete el trait: `describe()`. No sabes si es un mago o una poción, y no te hace falta.

## La forma larga: `<T: Trait>`

`impl Trait` es un atajo. La forma completa es un genérico con un bound, como en la primera lección:

```rust
trait Describe {
    fn describe(&self) -> String;
}

impl Describe for u32 {
    fn describe(&self) -> String {
        format!("{self} monedas")
    }
}

fn announce<T: Describe>(item: &T) {
    println!("¡Atención! Llega {}", item.describe());
}

fn announce_all<T: Describe>(items: &[T]) {
    for item in items {
        announce(item);
    }
}

fn main() {
    announce_all(&[5, 10]);
}
```

¿Cuándo usar cada una? Con `impl Trait`, cada parámetro puede ser de un tipo distinto. Con `T`, todos los que usen `T` tienen que ser del **mismo** tipo. Y en `&[T]` necesitas `T`: es un slice de elementos todos iguales.

## Varios bounds: `+` y `where`

Si necesitas que el tipo sepa hacer varias cosas, súmalas con `+`:

```rust
use std::fmt::Display;

fn show_bigger<T: PartialOrd + Display>(a: T, b: T) {
    if a >= b {
        println!("gana {a}");
    } else {
        println!("gana {b}");
    }
}

fn main() {
    show_bigger(3, 8);
    show_bigger("rana", "garza");
}
```

Cuando la firma se alarga, `where` mueve las condiciones a su propia línea. Significa exactamente lo mismo:

```rust
use std::fmt::{Debug, Display};

fn report<T, U>(label: T, value: U) -> String
where
    T: Display,
    U: Debug + Clone,
{
    format!("{label}: {:?}", value.clone())
}

fn main() {
    println!("{}", report("pociones", vec![1, 2]));
}
```

## Devolver `impl Trait`

También puedes devolver "algo que implementa un trait" sin decir el tipo exacto:

```rust
trait Describe {
    fn describe(&self) -> String;
}

struct Lantern {
    hours: u32,
}

impl Describe for Lantern {
    fn describe(&self) -> String {
        format!("un farol para {} horas", self.hours)
    }
}

fn starter_gear() -> impl Describe {
    Lantern { hours: 8 }
}

fn main() {
    println!("{}", starter_gear().describe());
}
```

Quien llama solo sabe que puede usar `describe()`. Ojo: la función tiene que devolver siempre el **mismo** tipo; no puede devolver un `Lantern` en un `if` y una `Potion` en el `else`. Para eso hacen falta los trait objects, dos pisos más arriba.

## Misión

Una pregunta, un hueco y la báscula de las cargas de la torre.
