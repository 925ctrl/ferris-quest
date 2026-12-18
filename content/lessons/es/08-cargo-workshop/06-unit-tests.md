---
title: "Tests unitarios"
summary: "Escribir tus propios tests con #[test], assert_eq!, should_panic y tests que devuelven Result."
zone: 8
order: 6
xp: 70
exercises: [test-quiz, test-fill, test-split]
---

Cada reto de código de este curso viene con tests: funciones que comprueban tu solución y que ves como objetivos de la misión. Ahora te toca el otro lado: escribir los tuyos. Un test es simplemente una función que **hace panic si algo va mal**. Si termina sin panic, el test pasa.

## El módulo de tests

La costumbre en Rust es poner los tests unitarios en el mismo archivo que el código, en un módulo `tests` al final:

```rust
pub fn add_xp(current: u32, gained: u32) -> u32 {
    current.saturating_add(gained)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_xp() {
        assert_eq!(add_xp(10, 5), 15);
    }

    #[test]
    fn never_overflows() {
        assert_eq!(add_xp(u32::MAX, 1), u32::MAX);
    }
}
```

Pieza por pieza:

- `#[cfg(test)]` dice: «compila este módulo **solo** al ejecutar los tests». En `cargo build` no existe, así que no engorda tu programa.
- `use super::*;` trae todo el módulo padre, el del código que se prueba. Como `tests` es un hijo, ve también las funciones privadas: en Rust se pueden probar directamente.
- `#[test]` marca cada función de test. Cargo las encuentra todas y las ejecuta.

Se ejecutan con `cargo test`:

```text
running 2 tests
test tests::adds_xp ... ok
test tests::never_overflows ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## Las macros de comprobación

| Macro | Hace panic si... |
| --- | --- |
| `assert!(cond)` | `cond` es `false`. |
| `assert_eq!(a, b)` | `a != b`. Muestra los dos valores. |
| `assert_ne!(a, b)` | `a == b`. |

Las tres aceptan un mensaje propio al final, con el mismo formato que `println!`, para explicar qué falló:

```rust
fn main() {
    let level = 3;
    let names = ["Ana", "Leo"];
    assert!(level > 0, "el nivel debería ser positivo, es {level}");
    assert_eq!(names.len(), 2, "faltan jugadores: {names:?}");
    assert_ne!(names[0], names[1]);
    println!("todo en orden");
}
```

Como ves, también se pueden usar fuera de los tests: un `assert!` en el código normal comprueba algo que **tiene** que ser cierto y para el programa si no lo es.

Para usar `assert_eq!` con tus tipos, deben implementar `PartialEq` (para comparar) y `Debug` (para mostrarlos si fallan). Lo normal es derivarlos: `#[derive(Debug, PartialEq)]`.

## Probar que algo hace panic

A veces lo correcto **es** el panic, por ejemplo al recibir datos imposibles. Con `#[should_panic]` el test pasa solo si hay panic. Añadiendo `expected`, además el mensaje debe contener ese texto, para no aceptar un panic por otro motivo:

```rust
pub fn share(coins: u32, crew: u32) -> u32 {
    if crew == 0 {
        panic!("no hay tripulación con quien repartir");
    }
    coins / crew
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_evenly() {
        assert_eq!(share(10, 3), 3);
    }

    #[test]
    #[should_panic(expected = "no hay tripulación")]
    fn empty_crew_panics() {
        share(10, 0);
    }
}
```

## Tests que devuelven `Result`

Un test también puede devolver `Result<(), E>`: pasa si da `Ok(())` y falla si da `Err`. Así puedes usar `?` dentro, muy cómodo cuando lo que pruebas devuelve `Result`:

```rust
pub fn parse_level(text: &str) -> Result<u32, String> {
    text.trim().parse().map_err(|_| format!("nivel no válido: {text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_levels() -> Result<(), String> {
        let level = parse_level(" 7 ")?;
        assert_eq!(level, 7);
        Ok(())
    }
}
```

## Elegir qué tests ejecutar

```sh
cargo test                  # todos
cargo test share            # solo los que tienen "share" en el nombre
cargo test -- --ignored     # solo los marcados con #[ignore]
cargo test -- --nocapture   # muestra los println! de los tests que pasan
```

`#[ignore]`, puesto debajo de `#[test]`, aparta un test que es muy lento: no se ejecuta salvo que lo pidas.

## ¿Qué probar?

Un buen test prueba **una** cosa y su nombre la dice (`never_overflows`, `empty_crew_panics`). Prueba los casos normales, pero sobre todo los bordes: la lista vacía, el cero, el máximo, el texto con espacios. Ahí es donde se esconden los fallos.

## Misión

Una pregunta, unas comprobaciones por completar y un reparto del botín con sus tests, incluido el del panic.
