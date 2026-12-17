---
title: "Las tres reglas del ownership"
summary: "Cada valor tiene un dueño, solo uno, y se libera cuando su dueño sale del scope."
zone: 2
order: 3
xp: 50
exercises: [owner-rules-quiz, scope-quiz, scope-fix]
---

Todo el sistema de ownership se resume en **tres reglas**. Apréndetelas: el resto de la zona son consecuencias de ellas.

1. Cada valor en Rust tiene un **dueño** (*owner*): la variable que lo guarda.
2. Un valor solo puede tener **un dueño a la vez**.
3. Cuando el dueño sale de su **scope**, el valor se libera (*drop*).

## El scope

El **scope** (ámbito) de una variable es la parte del código donde es válida. Empieza donde la declaras con `let` y termina en la llave `}` que cierra su bloque.

```rust
fn main() {
    let coins = 10; // coins es válida desde aquí
    {
        let gem = String::from("rubí"); // gem es válida desde aquí
        println!("Tengo {coins} monedas y un {gem}");
    } // aquí termina el scope de gem: el String se libera
    println!("Sigo teniendo {coins} monedas");
} // aquí termina el scope de coins
```

Si intentas usar una variable fuera de su scope, el compilador no la encuentra:

```rust compile_fail=E0425
fn main() {
    {
        let gem = String::from("rubí");
        println!("{gem}");
    }
    println!("{gem}");
}
```

El error dice `cannot find value gem in this scope` ("no se encuentra el valor gem en este scope").

## Drop: la memoria se libera sola

Cuando `gem` sale de su scope, Rust llama automáticamente a una función especial, `drop`, que devuelve al sistema la memoria del heap donde estaban las letras de `"rubí"`.

No tienes que hacer nada: ni liberar a mano como en C, ni esperar a un recolector de basura. Como cada valor tiene **un solo dueño**, Rust sabe exactamente cuándo liberarlo: cuando ese dueño desaparece. Ni antes (estaría en uso) ni después (sería memoria desperdiciada).

## Misión

Dos preguntas y un código que no compila porque una variable vive demasiado poco.
