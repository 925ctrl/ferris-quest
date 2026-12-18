---
title: "Enums con datos"
summary: "Variantes que llevan valores dentro."
zone: 3
order: 5
xp: 60
exercises: [enum-data-quiz, enum-data-order, enum-data-price]
---

Lo que hace a los enums de Rust tan potentes es que **cada variante puede llevar datos**, y cada una los suyos.

```rust
enum Field {
    Empty,
    Planted(String),
    Fenced { width: u32, height: u32 },
}

fn describe(field: &Field) -> String {
    match field {
        Field::Empty => String::from("Un campo vacío"),
        Field::Planted(crop) => format!("Un campo de {crop}"),
        Field::Fenced { width, height } => format!("Un corral de {} m²", width * height),
    }
}

fn main() {
    let farm = [
        Field::Empty,
        Field::Planted(String::from("trigo")),
        Field::Fenced { width: 4, height: 3 },
    ];
    for field in &farm {
        println!("{}", describe(field));
    }
}
```

Las tres variantes son distintas:

- `Empty` no lleva nada.
- `Planted(String)` lleva un valor, como un tuple struct.
- `Fenced { width, height }` lleva campos con nombre, como un struct.

Pero las tres son el **mismo tipo**, `Field`, así que caben en el mismo array y las acepta la misma función. Con structs necesitarías tres tipos distintos.

## Sacar los datos con `match`

Para leer los datos de una variante, el `match` los **desempaqueta** en variables. En el brazo `Field::Planted(crop)`, `crop` toma el `String` que hay dentro. En el brazo `Fenced`, `width` y `height` toman los valores de los campos del mismo nombre.

Como `describe` recibe `&Field`, esas variables son referencias a los datos: el `match` no se queda con nada, solo mira.

## Un ejemplo de juego

Los enums con datos son perfectos para describir **acciones** o **mensajes**, donde cada tipo trae información distinta:

```rust
enum Command {
    Water,
    Plant(String),
    Sell { item: String, amount: u32 },
}

fn run(command: Command) {
    match command {
        Command::Water => println!("Riegas los campos"),
        Command::Plant(seed) => println!("Plantas {seed}"),
        Command::Sell { item, amount } => println!("Vendes {amount} de {item}"),
    }
}

fn main() {
    run(Command::Plant(String::from("tomates")));
    run(Command::Sell { item: String::from("huevos"), amount: 12 });
    run(Command::Water);
}
```

Aquí `run` recibe el `Command` por valor, así que el `match` puede **mover** el `String` de dentro a `seed` o a `item`.

## Misión

Una pregunta, un enum para ordenar y una tienda que pone precio a cada producto.
