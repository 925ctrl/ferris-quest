---
title: "¿panic o Result?"
summary: "Cuándo parar el programa, cuándo devolver un error y tipos que siempre son válidos."
zone: 5
order: 9
xp: 70
exercises: [when-quiz, when-fill, when-health]
---

Ya tienes todas las herramientas. Falta la pregunta importante: cuando algo va mal, ¿provocas un panic o devuelves un `Result`?

## La regla

- **`Result`** cuando el fallo es **esperable**: el usuario escribe mal un número, falta una línea en un archivo, no queda stock. Quien llama puede hacer algo: avisar, pedirlo otra vez, usar un valor por defecto.
- **panic** cuando el fallo es un **bug**: algo que, si el programa estuviera bien escrito, no podría pasar. Seguir adelante sería peor que parar.

Un ejemplo de cada:

```rust
fn parse_age(text: &str) -> Result<u32, String> {
    text.trim()
        .parse()
        .map_err(|_| format!("'{text}' no es una edad"))
}

fn average(total: u32, count: u32) -> u32 {
    assert!(count > 0, "average necesita al menos un elemento");
    total / count
}

fn main() {
    println!("{:?}", parse_age("treinta")); // el usuario se equivocó: Result
    println!("{}", average(90, 3)); // llamar con 0 sería un bug: panic
}
```

## `assert!` y `unreachable!`

`assert!(condición, "mensaje")` provoca un panic si la condición es falsa. Sirve para dejar escrito, y comprobado, algo que crees que siempre se cumple:

```rust should_panic
fn average(total: u32, count: u32) -> u32 {
    assert!(count > 0, "average necesita al menos un elemento");
    total / count
}

fn main() {
    let empty: Vec<u32> = Vec::new();
    let total: u32 = empty.iter().sum();
    println!("{}", average(total, empty.len() as u32));
}
```

Ya conoces su primo `assert_eq!` de los tests. `unreachable!()` es para una rama de un `match` que nunca debería ejecutarse:

```rust
fn parity(n: u32) -> &'static str {
    match n % 2 {
        0 => "par",
        1 => "impar",
        _ => unreachable!("n % 2 solo puede ser 0 o 1"),
    }
}

fn main() {
    println!("{} {}", parity(4), parity(7));
}
```

El compilador no sabe que `n % 2` solo puede dar 0 o 1, así que te obliga a cubrir el resto con `_`. `unreachable!` dice "esto no pasa nunca; si pasa, es un bug". (El `&'static str` es un texto escrito en el propio programa; lo entenderás en la Torre de los Traits.)

## Tipos que siempre son válidos

Una idea muy de Rust: en vez de comprobar los datos en cada función, compruébalos **una vez**, al crear el valor. Si `new` devuelve un `Result`, todo valor que exista ya pasó el control:

```rust
#[derive(Debug)]
struct Potion {
    dose: u32,
}

impl Potion {
    fn new(dose: u32) -> Result<Potion, String> {
        if dose == 0 || dose > 10 {
            return Err(format!("dosis inválida: {dose} (tiene que estar entre 1 y 10)"));
        }
        Ok(Potion { dose })
    }

    fn half(&self) -> u32 {
        // Aquí no hace falta comprobar nada: dose siempre está entre 1 y 10.
        self.dose.div_ceil(2)
    }
}

fn main() {
    match Potion::new(7) {
        Ok(p) => println!("media dosis: {}", p.half()),
        Err(e) => println!("{e}"),
    }
    println!("{:?}", Potion::new(50).map(|p| p.half()));
}
```

`div_ceil(2)` divide redondeando hacia arriba. Los métodos como `half` no tienen que desconfiar: el `Result` de `new` ya filtró los valores malos. En el Taller de Cargo aprenderás a hacer el campo privado, para que nadie pueda saltarse `new` desde fuera.

## Resumen del pantano

- `panic!`, `unwrap`, `expect`, `assert!`: para bugs y para atajos donde el fallo es imposible.
- `Result` con `?`: para todo lo que puede fallar de forma normal.
- `map_err`, `ok_or`, `From`: para convertir un error en el que necesitas.
- Enum propio con `Display` en bibliotecas; `Box<dyn Error>` en `main` y programas pequeños.

## Misión

Una pregunta, dos huecos y la barra de vida de un aventurero.
