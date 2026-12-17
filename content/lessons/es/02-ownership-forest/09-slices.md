---
title: "Slices"
summary: "Referencias a un trozo de un texto o de un array."
zone: 2
order: 9
xp: 70
exercises: [slice-range-quiz, slice-fill-sum, slice-first-word]
---

Un **slice** (rebanada) es una referencia a una parte de una colección, en vez de a la colección entera. No es dueño de nada: solo mira un trozo de algo que pertenece a otro.

## Slices de texto

Con un rango entre corchetes tomas un trozo de un texto:

```rust
fn main() {
    let quest = String::from("Bosque del Ownership");
    let first = &quest[0..6];
    let last = &quest[11..20];
    println!("[{first}] [{last}]");
}
```

Igual que en `for`, el final del rango no se incluye: `0..6` son las posiciones 0 a 5. Puedes omitir un extremo: `&quest[..6]` empieza al principio y `&quest[11..]` llega hasta el final.

```text
quest: B o s q u e   d e l   O w n e r s h i p
       0 1 2 3 4 5 6 7 8 9 10 ...             20
       └─ &quest[0..6] ┘       └─ &quest[11..] ┘
```

El tipo de un slice de texto es... `&str`. Ahora sabes qué es de verdad un `&str`: una referencia a un trozo de texto. Los textos entre comillas son slices de texto guardado dentro del programa.

**Cuidado**: las posiciones son de **bytes**, no de letras. Una letra como `ñ` ocupa 2 bytes, y si cortas por la mitad de una el programa se detiene con un panic.

## Encontrar posiciones con `char_indices`

Para cortar en el sitio justo, `.char_indices()` recorre el texto y te da, para cada letra, una tupla con su **posición en bytes** y la propia letra. Esas posiciones siempre son puntos de corte válidos:

```rust
fn main() {
    let text = "año nuevo";
    for (i, c) in text.char_indices() {
        if c == ' ' {
            println!("El espacio está en el byte {i}");
            println!("Antes del espacio: {}", &text[..i]);
        }
    }
}
```

(`for (i, c) in ...` desempaqueta cada tupla en dos variables.)

## Los slices protegen el original

Como un slice es un préstamo, aplica la regla de oro: mientras exista, nadie puede modificar el original.

```rust compile_fail=E0502
fn main() {
    let mut name = String::from("Ferris el cangrejo");
    let short = &name[..6];
    name.clear(); // vaciar el texto: necesita &mut
    println!("{short}");
}
```

Sin esta regla, `short` apuntaría a un texto que ya se borró.

## Slices de arrays

Lo mismo funciona con arrays. El tipo de un slice de `i32` es `&[i32]`:

```rust
fn total(values: &[i32]) -> i32 {
    let mut sum = 0;
    for v in values {
        sum += v;
    }
    sum
}

fn main() {
    let scores = [10, 20, 30, 40];
    println!("Todos: {}", total(&scores));
    println!("Los dos del medio: {}", total(&scores[1..3]));
}
```

Una función que recibe `&[i32]` acepta un array entero o cualquier trozo suyo.

## Misión

Una pregunta, un hueco, y una función que devuelve la primera palabra de un texto como slice.
