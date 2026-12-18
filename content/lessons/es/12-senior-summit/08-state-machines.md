---
title: "Modelar con tipos"
summary: "Hacer imposibles los estados imposibles: enums con datos como máquinas de estado, transiciones que consumen self y módulos por capas."
zone: 12
order: 8
xp: 80
exercises: [state-quiz, state-order, order-flow]
---

Muchos errores de los programas no son cuentas mal hechas, sino **estados que no deberían existir**: un pedido enviado pero sin pagar, un usuario "conectado" sin sesión, una partida terminada con un turno pendiente. En Rust puedes diseñar tus tipos para que esos estados **no se puedan representar**. Es la idea más rentable de toda la cumbre.

## El problema de los campos opcionales

Así se modela un pedido en muchos lenguajes:

```rust
struct Order {
    items: Vec<String>,
    paid: bool,
    amount: Option<u32>,
    tracking: Option<String>,
}

fn main() {
    // Shipped but not paid, with a tracking number and no amount: nothing stops it.
    let broken = Order { items: vec![], paid: false, amount: None, tracking: Some("XYZ".to_string()) };
    println!("{} {} {:?} {:?}", broken.items.len(), broken.paid, broken.amount, broken.tracking);
}
```

Con dos `bool` y dos `Option` hay 16 combinaciones, y solo 3 o 4 tienen sentido. Cada función tiene que comprobar a mano que el pedido está en un estado coherente, y basta con que una se olvide.

## Un enum, un estado

Con un enum cada estado lleva **exactamente** los datos que tiene sentido que lleve:

```rust
#[derive(Debug)]
enum Order {
    Cart { items: Vec<String> },
    Paid { items: Vec<String>, amount: u32 },
    Shipped { items: Vec<String>, tracking: String },
}

fn describe(order: &Order) -> String {
    match order {
        Order::Cart { items } => format!("carrito con {} cosas", items.len()),
        Order::Paid { items, amount } => format!("{} cosas pagadas: {amount} monedas", items.len()),
        Order::Shipped { items, tracking } => format!("{} cosas enviadas, seguimiento {tracking}", items.len()),
    }
}

fn main() {
    let order = Order::Shipped { items: vec!["poción".to_string()], tracking: "FQ-1".to_string() };
    println!("{}", describe(&order));
    println!("{:?}", Order::Paid { items: vec![], amount: 10 });
    println!("{}", describe(&Order::Cart { items: vec![] }));
}
```

Ahora un pedido enviado **siempre** tiene número de seguimiento, y uno en el carrito **nunca** tiene importe. No hay nada que comprobar: el tipo lo garantiza, y `match` te obliga a tratar todos los estados.

## Transiciones que consumen `self`

Los cambios de estado se escriben como métodos que **consumen** el valor y devuelven el siguiente. Si la transición no está permitida, devuelven un error:

```rust
#[derive(Debug)]
enum Quest {
    Available,
    Active { progress: u32 },
    Done { reward: u32 },
}

impl Quest {
    fn accept(self) -> Result<Quest, String> {
        match self {
            Quest::Available => Ok(Quest::Active { progress: 0 }),
            other => Err(format!("no se puede aceptar una misión {other:?}")),
        }
    }

    fn advance(self, steps: u32) -> Result<Quest, String> {
        match self {
            Quest::Active { progress } if progress + steps >= 10 => Ok(Quest::Done { reward: 50 }),
            Quest::Active { progress } => Ok(Quest::Active { progress: progress + steps }),
            other => Err(format!("no se puede avanzar una misión {other:?}")),
        }
    }
}

fn main() -> Result<(), String> {
    let quest = Quest::Available.accept()?.advance(4)?.advance(7)?;
    if let Quest::Done { reward } = &quest {
        println!("misión completada: {reward} monedas");
    }
    println!("{:?}", quest.accept());
    Ok(())
}
```

Al consumir `self`, el valor viejo deja de existir: nadie puede seguir usando la misión "disponible" después de aceptarla. Es la versión con enums del typestate de la lección 5: más flexible (el estado se decide al ejecutar, puede guardarse en un `Vec` o venir de una base de datos) a cambio de comprobar las transiciones con `match` en vez de con el compilador.

## Parse, don't validate (otra vez)

La misma idea en los bordes: convierte los datos que llegan (texto, JSON, formularios) en tipos **que solo pueden ser válidos** lo antes posible, y trabaja con esos tipos en el resto del programa. Un `Email` validado, un `Order::Paid` con su importe, un `NonZeroU32`. Cada comprobación se hace una vez y el compilador recuerda el resultado.

## Módulos por capas

Cuando el proyecto crece, la estructura de carpetas puede seguir la misma idea del núcleo y los bordes:

```text
src/
├── main.rs        // wires everything together: reads config, builds adapters, starts
├── domain/        // the core: types like Order, rules, ports (traits). No I/O.
│   ├── mod.rs
│   └── order.rs
├── app.rs         // use cases: "place an order", using the domain and the ports
└── adapters/      // the edges: database, HTTP, files, real clock
    ├── mod.rs
    └── postgres.rs
```

`domain` no importa nada de `adapters`. Si el proyecto crece más, cada carpeta puede convertirse en un crate de un *workspace* (lo viste en el taller), y entonces el compilador **impide** que el dominio dependa de la base de datos, porque el crate `domain` ni siquiera la tiene en sus dependencias.

## Misión

Una pregunta sobre estados imposibles, una máquina de estados para ordenar y el flujo completo de un pedido de la tienda de la cumbre.
