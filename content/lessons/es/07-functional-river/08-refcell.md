---
title: "RefCell<T> y Rc<RefCell<T>>"
summary: "Mutabilidad interior: cambiar datos compartidos con las reglas comprobadas al ejecutar."
zone: 7
order: 8
xp: 80
exercises: [refcell-quiz, refcell-fill, refcell-chest]
---

Las reglas del préstamo dicen: o muchas referencias de lectura, o una sola de escritura. El compilador las comprueba antes de ejecutar, y eso es estupendo. Pero hay situaciones correctas que el compilador no sabe demostrar, como varios dueños con `Rc` que necesitan cambiar el dato compartido. Para ellas existe `RefCell<T>`.

## Préstamos comprobados al ejecutar

`RefCell<T>` guarda un valor y lleva la cuenta de sus préstamos **mientras el programa corre**:

- `.borrow()` da un préstamo de lectura (funciona como un `&T`).
- `.borrow_mut()` da un préstamo de escritura (funciona como un `&mut T`).

Y lo curioso: los dos se llaman sobre un `RefCell` **no mutable**. A esto se le llama **mutabilidad interior**: el valor de fuera no es `mut`, pero el de dentro se puede cambiar.

```rust
use std::cell::RefCell;

fn main() {
    let catches = RefCell::new(vec![3, 5]);
    catches.borrow_mut().push(8);
    println!("{:?}", catches.borrow()); // [3, 5, 8]
    println!("{}", catches.borrow().len()); // 3
}
```

`catches` no es `mut` y aun así le añadimos un 8.

## Las reglas siguen ahí

`RefCell` no se salta las reglas: solo cambia **cuándo** se comprueban. Si las rompes, en vez de un error de compilación tienes un panic:

```rust should_panic
use std::cell::RefCell;

fn main() {
    let coins = RefCell::new(10);
    let first = coins.borrow_mut();
    let second = coins.borrow_mut();
    println!("{first} {second}");
}
```

Dos préstamos de escritura a la vez: panic con `already borrowed`. Por eso conviene que los préstamos de un `RefCell` sean **cortos**: úsalos en una sola expresión, como `catches.borrow_mut().push(8)`, y el préstamo termina al final de esa línea.

## `Rc<RefCell<T>>`: compartido y modificable

Juntos, `Rc` da varios dueños y `RefCell` deja cambiar el valor. Es el patrón clásico para datos compartidos que cambian:

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Boat {
    name: String,
    log: Rc<RefCell<Vec<String>>>,
}

impl Boat {
    fn report(&self, event: &str) {
        self.log.borrow_mut().push(format!("{}: {event}", self.name));
    }
}

fn main() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let ana = Boat { name: String::from("Ana"), log: Rc::clone(&log) };
    let leo = Boat { name: String::from("Leo"), log: Rc::clone(&log) };

    ana.report("sale del muelle");
    leo.report("ve una garza");
    ana.report("pasa el puente");

    for line in log.borrow().iter() {
        println!("{line}");
    }
}
```

Fíjate en que `report` recibe `&self`, no `&mut self`, y aun así escribe en el registro. Las dos barcas escriben en **el mismo** `Vec`, y al final se ve todo en orden.

## `Cell<T>` para valores simples

Para tipos `Copy`, como los números, existe `Cell<T>`, más sencillo: en vez de préstamos, copia el valor con `get()` y lo reemplaza con `set()`. Nunca hace panic:

```rust
use std::cell::Cell;

fn main() {
    let visits = Cell::new(0);
    visits.set(visits.get() + 1);
    visits.set(visits.get() + 1);
    println!("{}", visits.get()); // 2
}
```

## ¿Cuándo usarlos?

Solo cuando haga falta. Si el compilador puede comprobar las reglas por ti (con `&mut` normal), es mejor: los errores salen antes de ejecutar. `RefCell` es para cuando necesitas compartir y cambiar a la vez, típicamente junto a `Rc`.

## Misión

Una pregunta, dos huecos y el cofre común de la tripulación.
