---
title: "panic!, unwrap y expect"
summary: "Errores que paran el programa y cuándo está bien usarlos."
zone: 5
order: 1
xp: 60
exercises: [panic-quiz, panic-fill-expect, panic-share]
---

Bienvenido al Pantano de Errores. Aquí el suelo se hunde a cada paso, así que vas a aprender a caminar con cuidado: qué hacer cuando algo sale mal.

Rust separa los errores en dos grupos:

- **Irrecuperables**: un fallo que nunca debería pasar, un bug. Lo único sensato es parar el programa. Para eso existe `panic!`.
- **Recuperables**: algo que puede fallar de forma normal, como leer un número que el usuario escribió mal. Para eso está `Result`, que ya conoces de la Granja de Structs.

## `panic!`

`panic!` detiene el programa al momento y muestra un mensaje:

```rust should_panic
fn main() {
    let depth = 120;
    if depth > 100 {
        panic!("¡El pantano es demasiado profundo: {depth} metros!");
    }
    println!("Esto no se imprime nunca");
}
```

Al ejecutarlo verás algo así:

```text
thread 'main' panicked at src/main.rs:4:9:
¡El pantano es demasiado profundo: 120 metros!
```

Igual que `println!`, acepta `{}` para meter valores en el mensaje. Rust también provoca un panic por su cuenta cuando haces algo imposible, como acceder a `v[10]` en un vector de 3 elementos.

## `unwrap`: "seguro que hay algo"

Ya viste `unwrap()` con `Option`: si hay `Some(valor)`, te da el valor; si hay `None`, provoca un panic. Con `Result` hace lo mismo: da lo de dentro de `Ok`, y si es `Err` hace panic.

```rust
fn main() {
    let steps: u32 = "12".parse().unwrap();
    println!("{steps} pasos");
}
```

Funciona porque `"12"` es un número. Pero si el texto fuera `"doce"`:

```rust should_panic
fn main() {
    let steps: u32 = "doce".parse().unwrap();
    println!("{steps} pasos");
}
```

El mensaje del panic es poco útil: `called Result::unwrap() on an Err value: ParseIntError { kind: InvalidDigit }`. ¿Qué número? ¿Dónde?

## `expect`: unwrap con explicación

`expect("mensaje")` hace lo mismo que `unwrap`, pero si falla muestra **tu** mensaje. Úsalo para explicar por qué crees que no puede fallar:

```rust
fn main() {
    let lanterns = vec![3, 1, 4];
    let first = lanterns.first().expect("la lista de faroles nunca está vacía");
    let max_depth: u32 = "40".parse().expect("40 es un número fijo");
    println!("{first} {max_depth}");
}
```

Si un día alguien deja la lista vacía, el mensaje dirá exactamente qué idea se rompió.

## ¿Cuándo vale la pena?

`unwrap` y `expect` son atajos. Están bien:

- En ejemplos, pruebas y programas rápidos.
- Cuando **sabes** que no puede fallar, como al leer `"40"` escrito en tu propio código. Entonces usa `expect` y deja el porqué escrito.

En el resto de casos, sobre todo con datos que vienen de fuera (un usuario, un archivo, la red), devuelve un `Option` o un `Result` y deja que quien llama decida. Este pantano trata justo de eso.

## Misión

Una pregunta, un hueco y una función que reparte monedas sin caerse al barro.
