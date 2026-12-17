---
title: "Métodos"
summary: "impl, &self, &mut self y funciones asociadas como new."
zone: 3
order: 2
xp: 60
exercises: [method-self-quiz, method-order-impl, method-barn]
---

En la lección anterior escribiste `is_ready(&pumpkin)`. Funciona, pero sería más natural preguntarle al propio cultivo: `pumpkin.is_ready()`. Para eso existen los **métodos**: funciones que viven dentro de un bloque `impl` del tipo.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

impl Crop {
    fn is_ready(&self) -> bool {
        self.days_left == 0
    }
}

fn main() {
    let pumpkin = Crop {
        name: String::from("Calabaza"),
        days_left: 0,
    };
    println!("¿{} lista? {}", pumpkin.name, pumpkin.is_ready());
}
```

El primer parámetro de un método es siempre `self`: la instancia sobre la que se llama. `&self` es la forma corta de `self: &Self`, y `Self` es el tipo del `impl` (aquí, `Crop`).

## Tres formas de recibir `self`

| Primer parámetro | Significa | Ejemplo |
| --- | --- | --- |
| `&self` | Solo mira la instancia. | `is_ready` |
| `&mut self` | La cambia. La variable tiene que ser `mut`. | `grow` |
| `self` | Se la queda: la instancia se mueve y ya no se puede usar después. | `harvest` |

Son las mismas reglas de ownership de la zona anterior, aplicadas al punto.

```rust
struct Crop {
    name: String,
    days_left: u32,
}

impl Crop {
    fn grow(&mut self) {
        if self.days_left > 0 {
            self.days_left -= 1;
        }
    }

    fn harvest(self) -> String {
        format!("Cosechaste: {}", self.name)
    }
}

fn main() {
    let mut wheat = Crop {
        name: String::from("Trigo"),
        days_left: 2,
    };
    wheat.grow();
    wheat.grow();
    println!("Quedan {} días", wheat.days_left);
    println!("{}", wheat.harvest());
}
```

Después de `wheat.harvest()`, `wheat` ya no existe: el método se lo quedó. Tiene sentido: no puedes cosechar dos veces el mismo trigo.

## Funciones asociadas: `new`

Una función dentro de `impl` que **no** recibe `self` es una **función asociada**. Se llama con `::` sobre el tipo, como `String::from`. La más habitual se llama `new` y sirve para construir instancias:

```rust
struct Crop {
    name: String,
    days_left: u32,
}

impl Crop {
    fn new(name: &str, days_left: u32) -> Self {
        Self {
            name: String::from(name),
            days_left,
        }
    }
}

fn main() {
    let corn = Crop::new("Maíz", 5);
    println!("{} tarda {} días", corn.name, corn.days_left);
}
```

`new` no es una palabra especial de Rust: es solo un nombre que todo el mundo usa por costumbre.

## Misión

Una pregunta sobre `self`, un `impl` para ordenar y un silo con sus propios métodos.
