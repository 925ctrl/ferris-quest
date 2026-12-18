---
title: "Documentación y doc tests"
summary: "Comentarios /// y //!, secciones habituales, ejemplos que se ejecutan como tests y cargo doc."
zone: 8
order: 8
xp: 70
exercises: [doc-quiz, doc-order, doc-slug]
---

Cuando abres la documentación de `Vec` o de `HashMap`, todo lo que lees (las explicaciones, los ejemplos, los enlaces) salió de comentarios en el propio código. Rust trae esa herramienta de serie, y tu código puede tener una documentación igual de buena con muy poco esfuerzo.

## Tres clases de comentario

- `//` es un comentario normal: para quien lee el código. No sale en la documentación.
- `///` documenta **lo que viene debajo**: una función, un struct, un campo, una variante...
- `//!` documenta **lo que lo contiene**: se pone al principio de `lib.rs` (para el crate entero) o de un módulo.

Dentro de los comentarios de documentación se escribe **Markdown**: `**negrita**`, listas, `código`, títulos con `#`... Y con corchetes, como [`Vec`], se crean enlaces a otros tipos.

## Una función bien documentada

```rust
//! Herramientas de la herrería del taller.

/// Forja una pieza con el metal y el número de golpes indicados.
///
/// Con 10 golpes o más sale una espada; con menos, un cuchillo.
///
/// # Examples
///
/// ```
/// use smithy::forge;
///
/// assert_eq!(forge("hierro", 12), Ok(String::from("espada de hierro")));
/// assert_eq!(forge("bronce", 3), Ok(String::from("cuchillo de bronce")));
/// ```
///
/// # Errors
///
/// Da un error si `hits` es 0: sin golpes no hay pieza.
///
/// ```
/// use smithy::forge;
///
/// assert!(forge("oro", 0).is_err());
/// ```
pub fn forge(metal: &str, hits: u32) -> Result<String, String> {
    if hits == 0 {
        return Err(String::from("sin golpes no hay pieza"));
    }
    let piece = if hits >= 10 { "espada" } else { "cuchillo" };
    Ok(format!("{piece} de {metal}"))
}
```

La costumbre es empezar con **una frase** que diga qué hace (es la que sale en los listados) y después dar detalles. Y hay secciones que todo el mundo reconoce:

| Sección | Qué cuenta |
| --- | --- |
| `# Examples` | Cómo se usa, con código. La más importante. |
| `# Errors` | Cuándo devuelve `Err` y por qué. |
| `# Panics` | Cuándo puede hacer panic. |
| `# Safety` | Para código `unsafe` (lo verás en la Mazmorra). |

Los títulos de sección se escriben en inglés por costumbre, aunque el texto vaya en otro idioma.

## Doc tests: ejemplos que se comprueban

Aquí viene lo mejor: los bloques de código dentro de la documentación **se ejecutan como tests** con `cargo test`. Cada uno se compila como un pequeño programa aparte que usa tu crate desde fuera (por eso empiezan con `use smithy::forge;`). Si el ejemplo deja de compilar o un `assert_eq!` falla, el test falla.

Así la documentación nunca miente: si cambias `forge` y te olvidas de actualizar el ejemplo, `cargo test` te avisa. Es la misma idea que usa este curso para comprobar todo su código.

Algunas líneas del ejemplo son necesarias pero distraen. Si empiezan por `# `, se ejecutan pero **no se muestran** en la documentación:

```rust
/// Suma la experiencia de varias misiones.
///
/// # Examples
///
/// ```
/// # use smithy::total_xp;
/// let xp = total_xp(&[50, 70, 80]);
/// assert_eq!(xp, 200);
/// ```
pub fn total_xp(quests: &[u32]) -> u32 {
    quests.iter().sum()
}
```

El lector ve solo las dos líneas importantes, y el test sigue teniendo su `use`.

## `cargo doc`

```sh
cargo doc --open
```

Genera la documentación de tu crate **y de todas sus dependencias** en HTML, y la abre en el navegador. Tiene el mismo aspecto que la de la biblioteca estándar, con buscador incluido. Cuando publicas un crate en crates.io, su documentación aparece sola en [docs.rs](https://docs.rs).

## ¿Qué documentar?

Todo lo `pub`: es lo que otros van a usar sin leer tu código por dentro. Una buena documentación dice **qué** hace, **cuándo** falla y **cómo** se usa con un ejemplo. El **cómo está hecho** va en comentarios `//` normales, junto al código.

## Misión

Una pregunta, una función documentada que ordenar y una función que debe cumplir lo que promete su documentación.
