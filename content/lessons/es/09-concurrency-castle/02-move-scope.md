---
title: "move y thread::scope"
summary: "Por qué un thread no puede tomar prestado sin más, cómo darle sus datos con move y cómo prestar con scope."
zone: 9
order: 2
xp: 70
exercises: [scope-quiz, scope-fill, scope-words]
---

En la lección anterior apareció un `move` delante de la closure del thread. No es decoración: sin él, muchas veces el código no compila. Veamos por qué, y cómo `thread::scope` permite prestar datos a los threads sin regalarlos.

## Un thread no puede tomar prestado sin más

```rust compile_fail=E0373
use std::thread;

fn main() {
    let soldiers = vec!["Ana", "Leo", "Mía"];
    let handle = thread::spawn(|| {
        println!("pasando lista: {soldiers:?}");
    });
    handle.join().unwrap();
}
```

La closure solo **lee** `soldiers`, así que intenta tomarla prestada. Pero el compilador se niega: `closure may outlive the current function, but it borrows soldiers`. Para `spawn`, un thread puede vivir **más que la función que lo lanzó**: nada obliga a hacer `join`, y `main` podría terminar y liberar `soldiers` mientras el thread aún la lee. Esa referencia quedaría colgando, y Rust no lo permite.

Por eso `thread::spawn` exige que la closure sea `'static`: que no tome prestado nada que pueda desaparecer antes que ella.

## `move`: el thread se lleva sus datos

La solución más común es `move`: la closure se queda con la **propiedad** de lo que usa. Ya no hay préstamo, así que no hay nada que pueda quedar colgando:

```rust
use std::thread;

fn main() {
    let soldiers = vec!["Ana", "Leo", "Mía"];
    let handle = thread::spawn(move || {
        println!("pasando lista: {soldiers:?}");
        soldiers.len()
    });
    println!("{} soldados en la muralla", handle.join().unwrap());
}
```

El precio es que `soldiers` ya es del thread: después del `spawn`, `main` no puede usarla. Si `main` también la necesita, se clona antes y cada uno se queda con la suya. Y si el thread devuelve algo, como aquí la longitud, `join` se lo da a `main`.

## `thread::scope`: prestar con garantía

A veces lo que quieres es justo prestar: que varios threads lean (o cambien) datos de la función y, al acabar, seguir usándolos. Para eso existe `thread::scope`:

```rust
use std::thread;

fn main() {
    let walls = vec![12, 7, 30, 5];
    let mut repairs = 0;

    thread::scope(|s| {
        s.spawn(|| {
            let total: u32 = walls.iter().sum();
            println!("piedras en total: {total}");
        });
        s.spawn(|| {
            println!("muro más alto: {:?}", walls.iter().max());
        });
        s.spawn(|| {
            repairs = walls.iter().filter(|h| **h < 10).count();
        });
    });

    // Aquí todos los threads del scope ya terminaron.
    println!("{walls:?}, muros que reparar: {repairs}");
}
```

`thread::scope` recibe una closure con un `s` (el *scope*), y los threads se lanzan con `s.spawn`. La clave: **`scope` no termina hasta que todos sus threads han terminado**. Hace el `join` él solo. Como el compilador sabe que ningún thread sobrevive al scope, deja que tomen prestado lo que hay fuera, sin `move` y sin `'static`.

Las reglas del préstamo siguen valiendo: dos threads leen `walls` a la vez (muchas lecturas, bien), y uno escribe en `repairs` (una sola escritura, bien). Si dos threads intentaran cambiar `repairs`, no compilaría.

## Partir el trabajo en trozos

Un uso muy típico: dividir un slice en trozos que no se tocan, y que cada thread **modifique** el suyo. `chunks_mut` da trozos `&mut` separados, así que no hay conflicto:

```rust
use std::thread;

fn main() {
    let mut torches = vec![1, 2, 3, 4, 5, 6, 7];

    thread::scope(|s| {
        for part in torches.chunks_mut(3) {
            s.spawn(move || {
                for torch in part {
                    *torch *= 10;
                }
            });
        }
    });

    println!("{torches:?}"); // [10, 20, 30, 40, 50, 60, 70]
}
```

Aquí `move` mueve dentro del thread **el préstamo** `part` (un `&mut [i32]`), no el vector entero. Cada thread se lleva su trozo, y al salir del scope `torches` vuelve a estar disponible, con todo cambiado.

Los scoped threads también pueden devolver valores: `s.spawn` devuelve un handle con su `join()`, igual que `thread::spawn`.

## ¿Cuál usar?

- `thread::scope` cuando el trabajo empieza y acaba dentro de una función y quieres usar sus datos sin copiarlos.
- `thread::spawn` con `move` cuando el thread debe seguir vivo por su cuenta (un servidor, un vigía que no termina) y necesita ser dueño de lo suyo.

## Misión

Una pregunta, un hueco con `scope` y un escriba que cuenta y copia pergaminos con varios threads a la vez.
