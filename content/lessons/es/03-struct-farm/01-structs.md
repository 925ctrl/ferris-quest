---
title: "Structs"
summary: "Agrupar datos relacionados bajo un mismo nombre."
zone: 3
order: 1
xp: 50
exercises: [struct-quiz, struct-fill-fields, struct-plant]
---

Bienvenido a la granja. Aquí cada cultivo tiene un nombre, unos días hasta la cosecha y un precio. Podrías guardar cada dato en una variable suelta, pero es fácil perder la pista de cuál va con cuál. Un **struct** los agrupa bajo un solo nombre.

```rust
struct Crop {
    name: String,
    days_left: u32,
    price: u32,
}

fn main() {
    let carrot = Crop {
        name: String::from("Zanahoria"),
        days_left: 3,
        price: 5,
    };
    println!("{}: {} días, {} monedas", carrot.name, carrot.days_left, carrot.price);
}
```

- `struct Crop { ... }` **define** un tipo nuevo. Cada línea de dentro es un **campo** (*field*) con su nombre y su tipo.
- `Crop { name: ..., days_left: ..., price: ... }` **crea** un valor de ese tipo, una *instancia*. Hay que dar todos los campos, en cualquier orden.
- `carrot.name` lee un campo con un punto.

Por convención, los nombres de struct van en `UpperCamelCase` (`Crop`, `FarmAnimal`) y los campos en `snake_case`.

## Cambiar un campo

Para cambiar un campo, la instancia entera tiene que ser `mut`. Rust no deja marcar como mutable solo un campo.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

fn main() {
    let mut tomato = Crop {
        name: String::from("Tomate"),
        days_left: 2,
    };
    tomato.days_left -= 1;
    println!("{} estará listo en {} días", tomato.name, tomato.days_left);
}
```

## Funciones que crean structs

Lo normal es tener una función que construye la instancia. Si un parámetro se llama igual que el campo, puedes escribir solo el nombre: `name` en vez de `name: name`. Se llama *field init shorthand*.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

fn plant(name: &str, days_left: u32) -> Crop {
    Crop {
        name: String::from(name),
        days_left,
    }
}

fn main() {
    let corn = plant("Maíz", 5);
    println!("{} tarda {} días", corn.name, corn.days_left);
}
```

## Structs y ownership

Un struct es **dueño** de sus campos. Por eso `name` es un `String` y no un `&str`: el cultivo guarda su propio nombre. Y como cualquier valor, un struct se puede prestar: una función que solo lo mira recibe `&Crop`.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

fn is_ready(crop: &Crop) -> bool {
    crop.days_left == 0
}

fn main() {
    let pumpkin = Crop {
        name: String::from("Calabaza"),
        days_left: 0,
    };
    println!("¿{} lista? {}", pumpkin.name, is_ready(&pumpkin));
}
```

Si en `main` hubieras escrito `is_ready(pumpkin)` con un parámetro `Crop`, el cultivo se habría movido a la función y no podrías volver a usarlo.

## Misión

Una pregunta, un hueco y tus primeras funciones con structs.
