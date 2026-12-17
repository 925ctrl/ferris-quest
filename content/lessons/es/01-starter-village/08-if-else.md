---
title: "Decisiones con if"
summary: "if, else if, else, comparaciones y if como expresión."
zone: 1
order: 8
xp: 60
exercises: [if-bool-quiz, if-fill-else, if-rank]
---

Con `if` tu programa toma decisiones: ejecuta un bloque solo si una condición es verdadera.

```rust
fn main() {
    let hp = 3;
    if hp < 5 {
        println!("¡Cuidado, te queda poca vida!");
    } else {
        println!("Estás en forma.");
    }
}
```

## Comparaciones y lógica

| Operador | Significa |
| --- | --- |
| `==` | igual a (¡dos signos `=`!) |
| `!=` | distinto de |
| `<`, `<=` | menor, menor o igual |
| `>`, `>=` | mayor, mayor o igual |
| `&&` | y (las dos condiciones) |
| `\|\|` | o (al menos una) |
| `!` | no (invierte `true` y `false`) |

Y para saber si un número es divisible por otro se usa `%`, el **resto** de la división: `10 % 3` es `1`, y `9 % 3` es `0`.

## Varias opciones: `else if`

```rust
fn main() {
    let gold = 42;
    if gold >= 100 {
        println!("Eres rico");
    } else if gold > 0 {
        println!("Tienes algo de oro");
    } else {
        println!("Bolsillos vacíos");
    }
}
```

Rust prueba las condiciones en orden y ejecuta solo la primera que se cumple.

## La condición tiene que ser `bool`

En otros lenguajes `if 1` funciona. En Rust no: la condición debe ser `true` o `false`.

```rust compile_fail=E0308
fn main() {
    let lives = 1;
    if lives {
        println!("Sigues vivo");
    }
}
```

Escribe la comparación completa: `if lives > 0`.

## `if` también es una expresión

Como `if` produce un valor, puedes guardarlo en una variable o devolverlo desde una función. Las dos ramas deben dar el mismo tipo:

```rust
fn main() {
    let level = 7;
    let title = if level >= 5 { "veterano" } else { "novato" };
    println!("Eres {title}");
}
```

## Misión

En el último reto asignas el rango de un aventurero según su puntuación.
