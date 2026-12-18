---
title: "Visibilidad: pub"
summary: "Qué se ve desde fuera de un módulo: funciones, campos, variantes, pub(crate) y pub(super)."
zone: 8
order: 2
xp: 60
exercises: [vis-quiz, vis-fill, vis-account]
---

En la lección anterior viste que todo lo de un módulo es privado salvo que lleve `pub`. Ahora vamos a ver con calma qué abre `pub` y qué no, porque esa decisión es la que separa la **parte pública** de tu código (lo que otros usan) de los **detalles** (lo que puedes cambiar cuando quieras).

## Funciones privadas

Llamar desde fuera a algo privado es un error de compilación:

```rust compile_fail=E0603
mod vault {
    fn open() -> u32 {
        100
    }
}

fn main() {
    println!("{}", vault::open());
}
```

El compilador dice `function open is private`. La regla completa es:

- Desde **dentro** de un módulo (y desde sus hijos) se ve todo.
- Desde **fuera**, solo lo que lleva `pub`, y solo si todos los módulos del camino también son visibles.

## Structs: los campos van aparte

Poner `pub` en un struct hace visible **el tipo**, pero cada campo sigue siendo privado hasta que le pongas su propio `pub`:

```rust compile_fail=E0616
mod bank {
    pub struct Account {
        pub owner: String,
        balance: u32,
    }

    pub fn open(owner: &str) -> Account {
        Account { owner: owner.to_string(), balance: 0 }
    }
}

fn main() {
    let acc = bank::open("Ana");
    println!("{}", acc.owner); // bien: `owner` es pub
    println!("{}", acc.balance); // error: `balance` es privado
}
```

¿Y esto para qué sirve? Para proteger las reglas de tu tipo. Si nadie de fuera puede tocar `balance`, nadie puede dejarlo en un valor imposible. Todo cambio pasa por tus métodos, que comprueban lo que haga falta:

```rust
mod bank {
    pub struct Account {
        pub owner: String,
        balance: u32,
    }

    impl Account {
        pub fn open(owner: &str) -> Self {
            Account { owner: owner.to_string(), balance: 0 }
        }

        pub fn deposit(&mut self, amount: u32) {
            self.balance += amount;
        }

        pub fn withdraw(&mut self, amount: u32) -> Result<(), String> {
            if amount > self.balance {
                return Err(String::from("no hay saldo suficiente"));
            }
            self.balance -= amount;
            Ok(())
        }

        pub fn balance(&self) -> u32 {
            self.balance
        }
    }
}

fn main() {
    let mut acc = bank::Account::open("Ana");
    acc.deposit(30);
    println!("{:?}", acc.withdraw(50)); // Err("no hay saldo suficiente")
    println!("{} tiene {}", acc.owner, acc.balance()); // Ana tiene 30
}
```

Un detalle importante: si un struct tiene algún campo privado, desde fuera **no se puede crear** con `Account { ... }`. Hay que usar un constructor como `open`. Por eso los tipos con reglas suelen tener un `new` o similar.

Un campo y un método pueden llamarse igual (`balance`): `acc.balance` sería el campo y `acc.balance()` el método. Es la forma habitual de dar un **getter**, que deja leer pero no escribir.

## Enums: todo o nada

Con los enums es al revés: si el enum es `pub`, **todas sus variantes** son públicas. Un enum con variantes escondidas no se podría usar en un `match` completo, así que no tendría sentido:

```rust
mod weather {
    pub enum Sky {
        Sunny,
        Rainy(u32),
    }
}

fn main() {
    for day in [weather::Sky::Sunny, weather::Sky::Rainy(12)] {
        match day {
            weather::Sky::Sunny => println!("¡a la playa!"),
            weather::Sky::Rainy(mm) => println!("llueven {mm} mm"),
        }
    }
}
```

## `pub(crate)` y `pub(super)`

A veces algo tiene que verse en más sitios que su módulo, pero no en todo el mundo. Para eso hay visibilidades intermedias:

| Escribes | Se ve desde |
| --- | --- |
| (nada) | El módulo y sus hijos. |
| `pub(super)` | Además, el módulo padre. |
| `pub(crate)` | Todo el crate, pero no otros crates que lo usen. |
| `pub` | Cualquiera. |

```rust
mod workshop {
    pub mod stock {
        pub(crate) fn count() -> u32 {
            7
        }

        pub(super) fn reorder() -> String {
            format!("pedir {} más", 10 - count())
        }
    }

    pub fn morning_check() -> String {
        stock::reorder() // `workshop` es el padre de `stock`
    }
}

fn main() {
    println!("{}", workshop::stock::count()); // pub(crate): visible en todo el crate
    println!("{}", workshop::morning_check());
}
```

`pub(crate)` es muy común en bibliotecas: el código se ayuda entre módulos sin que esas ayudas formen parte de lo que se publica.

## Una buena costumbre

Empieza con todo privado y abre solo lo que haga falta. Lo que es `pub` es una promesa: otros lo usarán, y cambiarlo les rompe el código. Lo privado lo puedes reescribir mañana sin que nadie lo note.

## Misión

Una pregunta, unos huecos con visibilidades y una cuenta del banco del taller que nadie pueda dejar en negativo.
