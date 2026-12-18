---
title: "Tests de integración"
summary: "La carpeta tests/, probar solo la parte pública y leer lo que cuenta cargo test."
zone: 8
order: 7
xp: 70
exercises: [integ-quiz, integ-common-quiz, test-report]
---

Los tests unitarios viven junto al código y prueban piezas sueltas, incluso las privadas. Pero también quieres saber si tu biblioteca funciona **como la usará otro**: solo con lo público, combinando varias piezas. Para eso están los **tests de integración**.

## La carpeta `tests/`

Los tests de integración van en una carpeta `tests/`, al lado de `src/`:

```text
smithy/
├── Cargo.toml
├── src/
│   └── lib.rs
└── tests/
    ├── forging.rs
    └── repairs.rs
```

Cargo trata **cada archivo** de `tests/` como un crate aparte, que usa tu biblioteca igual que la usaría un desconocido: con `use smithy::...` al principio y viendo solo lo que es `pub`. No hace falta `#[cfg(test)]`: Cargo solo compila esa carpeta al ejecutar `cargo test`.

Podemos imitarlo en un solo archivo. Imagina que el módulo `smithy` es tu biblioteca y el módulo `forging` es `tests/forging.rs`:

```rust
// Esto haría de src/lib.rs, la biblioteca `smithy`.
mod smithy {
    pub fn forge(metal: &str, hits: u32) -> String {
        format!("{} de {metal}", quality(hits))
    }

    fn quality(hits: u32) -> &'static str {
        if hits >= 10 { "espada" } else { "cuchillo" }
    }
}

// Y esto, de tests/forging.rs. Allí empezaría con `use smithy::forge;`.
#[cfg(test)]
mod forging {
    use crate::smithy::forge;

    #[test]
    fn many_hits_make_a_sword() {
        assert_eq!(forge("hierro", 12), "espada de hierro");
    }

    #[test]
    fn few_hits_make_a_knife() {
        assert_eq!(forge("bronce", 3), "cuchillo de bronce");
    }
}
```

La diferencia con los tests unitarios es justo lo que **no** pueden hacer: desde `tests/forging.rs` no hay forma de llamar a `quality`, que es privada. Se prueba a través de `forge`, como lo haría cualquier usuario.

## Solo para bibliotecas

Los tests de integración usan tu **biblioteca**. Si tu paquete solo tiene `src/main.rs`, no hay nada que importar desde `tests/`. Es otra razón para el patrón de la lección de crates: la lógica en `src/lib.rs` y un `main.rs` cortito que la llama.

## Código compartido entre tests

Si varios archivos de tests necesitan la misma ayuda (crear datos de prueba, por ejemplo), ponla en `tests/common/mod.rs`:

```text
tests/
├── common/
│   └── mod.rs      ← pub fn sample_metals() ...
├── forging.rs      ← mod common;  y luego common::sample_metals()
└── repairs.rs      ← mod common;
```

¿Por qué `common/mod.rs` y no `common.rs`? Porque Cargo trata cada `.rs` que esté directamente en `tests/` como un crate de tests, y `common.rs` aparecería en la salida como un archivo de tests vacío. Dentro de una subcarpeta, no.

## Leer la salida de `cargo test`

`cargo test` ejecuta tres tandas: los tests unitarios, los de cada archivo de `tests/` y los de la documentación (los verás en la próxima lección). Cuando algo falla, la salida dice qué y por qué:

```text
running 3 tests
test tests::shares_evenly ... ok
test tests::empty_crew_panics ... ok
test tests::reads_levels ... FAILED

failures:

---- tests::reads_levels stdout ----
thread 'tests::reads_levels' panicked at src/lib.rs:21:9:
assertion `left == right` failed
  left: 8
 right: 7

failures:
    tests::reads_levels

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

Fíjate en `left` y `right`: son los dos valores de `assert_eq!`, en el orden en que los escribiste. Por eso conviene poner siempre primero el valor calculado y después el esperado, y así lees el fallo sin pensar.

## Unitarios o de integración

- **Unitarios**: muchos, pequeños y rápidos. Prueban cada función por dentro, privadas incluidas.
- **De integración**: menos, más grandes. Prueban que las piezas encajan, usando solo lo público.

Un proyecto sano tiene de los dos.

## Misión

Dos preguntas y un lector de la salida de `cargo test`, que resume cuántos tests pasaron, fallaron o se ignoraron.
