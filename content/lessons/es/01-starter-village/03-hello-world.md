---
title: "¡Hola, mundo!"
summary: "Tu primer programa en Rust y la macro println!."
zone: 1
order: 3
xp: 50
exercises: [hello-macro-quiz, hello-fill-main, hello-order-main, hello-greet]
---

Todo programa de Rust que se puede ejecutar empieza en una función llamada `main`. Cuando lo ejecutas, Rust busca `main` y ejecuta lo que hay dentro, línea por línea.

```rust
fn main() {
    println!("¡Hola, mundo!");
}
```

- `fn` significa "función".
- `println!` imprime un texto y salta de línea. El `!` indica que es una **macro** (una herramienta especial de Rust), no una función normal.
- Cada instrucción termina con `;`.

## Error común: olvidar el `!`

Si escribes `println` sin `!`, Rust busca una *función* con ese nombre, no la encuentra y te avisa:

```rust compile_fail=E0423
fn main() {
    println("¡Hola, mundo!");
}
```

El compilador dice `cannot find function println` ("no encuentro la función println") y te sugiere: *use `!` to invoke the macro* ("usa `!` para llamar a la macro").

## Misión

Pon a prueba lo que has aprendido con los retos de abajo. El último es código de verdad: se ejecuta en el Rust Playground y la misión se completa cuando pasan todos los objetivos.
