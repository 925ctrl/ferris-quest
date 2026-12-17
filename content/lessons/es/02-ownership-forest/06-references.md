---
title: "Referencias y borrowing"
summary: "Usar un valor sin quedarte con él: &."
zone: 2
order: 6
xp: 60
exercises: [ref-quiz, ref-fill-borrow, ref-count-vowels]
---

Una **referencia** te deja usar un valor sin ser su dueño. Se crea con `&` y crear una referencia se llama **borrowing** (tomar prestado).

```rust
fn count_letters(text: &String) -> usize {
    text.len()
}

fn main() {
    let spell = String::from("Bola de fuego");
    let n = count_letters(&spell);
    println!("{spell} tiene {n} bytes");
}
```

`&spell` presta el texto a la función. Como `count_letters` no es la dueña, cuando termina no libera nada, y `spell` sigue siendo válida después.

```text
   text ──► spell ──► "Bola de fuego" (heap)
 (préstamo)  (dueña)
```

## Las referencias no pueden cambiar el valor

Igual que las variables, las referencias son inmutables por defecto. No puedes modificar lo que tomas prestado:

```rust compile_fail=E0596
fn add_power(text: &String) {
    text.push_str("!!!");
}

fn main() {
    let spell = String::from("Bola de fuego");
    add_power(&spell);
    println!("{spell}");
}
```

El error es `cannot borrow *text as mutable, as it is behind a & reference` ("no se puede tomar prestado como mutable, porque está detrás de una referencia `&`"). Para cambiarlo necesitas una referencia mutable, en la próxima misión.

## Mejor `&str` que `&String`

En la práctica, las funciones que solo leen un texto reciben `&str`, no `&String`. Así aceptan las dos cosas: un `&String` se convierte solo en `&str`, y los textos entre comillas ya son `&str`.

```rust
fn shout(text: &str) -> String {
    text.to_uppercase()
}

fn main() {
    let owned = String::from("ataque");
    println!("{}", shout(&owned));
    println!("{}", shout("defensa"));
}
```

## Recorrer las letras

Para revisar un texto letra a letra, `.chars()` te da cada `char` en orden y se usa con `for`:

```rust
fn main() {
    let word = "rust";
    for c in word.chars() {
        println!("{c}");
    }
}
```

## Misión

Una pregunta, un hueco para rellenar y una función que cuenta vocales de un texto prestado.
