---
title: "Bucles: loop y while"
summary: "Repetir código, salir con break y devolver un valor desde un bucle."
zone: 1
order: 9
xp: 60
exercises: [loop-break-quiz, loop-fill-while, loop-countdown]
---

Un **bucle** repite un bloque de código. Rust tiene tres: `loop`, `while` y `for`. Hoy toca los dos primeros.

## `loop`: para siempre (hasta `break`)

`loop` repite sin fin. Para salir se usa `break`:

```rust
fn main() {
    let mut steps = 0;
    loop {
        steps += 1;
        if steps == 3 {
            break;
        }
    }
    println!("Has dado {steps} pasos");
}
```

`break` también puede **devolver un valor**: el bucle entero se convierte en una expresión.

```rust
fn main() {
    let mut power = 1;
    let result = loop {
        power *= 2;
        if power > 100 {
            break power;
        }
    };
    println!("Primera potencia de 2 mayor que 100: {result}");
}
```

## `while`: mientras se cumpla

`while` repite mientras la condición sea verdadera. Comprueba la condición **antes** de cada vuelta:

```rust
fn main() {
    let mut hp = 10;
    while hp > 0 {
        println!("Te quedan {hp} puntos de vida");
        hp -= 4;
    }
    println!("¡Derrotado!");
}
```

¿Ves el peligro? Si `hp` nunca llegara a 0, el bucle no terminaría jamás. Asegúrate siempre de que algo dentro del bucle acerca la condición a `false`.

## `continue`

`continue` salta el resto de la vuelta actual y pasa a la siguiente:

```rust
fn main() {
    let mut n = 0;
    while n < 6 {
        n += 1;
        if n % 2 == 0 {
            continue;
        }
        println!("{n} es impar");
    }
}
```

## Misión

En el último reto escribes una cuenta atrás que suma números.
