---
title: "String a fondo"
summary: "UTF-8, bytes y chars: por qué no puedes hacer text[0]."
zone: 4
order: 3
xp: 60
exercises: [utf8-quiz, string-fill-concat, string-initials]
---

En el Bosque del Ownership conociste `String` y `&str`. Ahora toca entender **cómo** guardan el texto, porque explica varias cosas que al principio sorprenden.

## Un String es una lista de bytes

Por dentro, un `String` es un `Vec<u8>`: una lista de bytes. El texto se guarda en **UTF-8**, la codificación que permite escribir cualquier idioma. En UTF-8, cada carácter ocupa entre 1 y 4 bytes:

```rust
fn main() {
    println!("{}", "hola".len()); // 4
    println!("{}", "piña".len()); // 5
    println!("{}", "🦀".len()); // 4
}
```

`len()` cuenta **bytes**, no letras. La `ñ` ocupa 2 bytes y el cangrejo 4.

## No puedes indexar un String

Como una letra puede ocupar varios bytes, Rust no te deja pedir "la letra en la posición 0" con `[]`:

```rust compile_fail=E0277
fn main() {
    let fruit = String::from("piña");
    let first = fruit[0];
    println!("{first}");
}
```

¿Qué debería devolver `fruit[2]`? En `"piña"`, el byte 2 es solo la primera mitad de la `ñ`. En lugar de darte medio carácter, Rust no compila.

## Recorrer chars

Para trabajar letra a letra usa `chars()`, que da cada carácter como un `char`:

```rust
fn main() {
    let word = "piña";
    for c in word.chars() {
        print!("[{c}] ");
    }
    println!();
    println!("{} letras", word.chars().count()); // 4
}
```

`chars().count()` sí cuenta letras. Si alguna vez necesitas los bytes, existe `bytes()`.

Para la primera letra no hace falta un bucle: `chars().next()` da un `Option<char>`, que es `None` si el texto está vacío.

```rust
fn main() {
    let word = "ñame";
    match word.chars().next() {
        Some(c) => println!("Empieza por {c}"),
        None => println!("Está vacío"),
    }
}
```

## Unir textos

Ya conoces `push_str`. Hay otras dos formas de juntar textos:

```rust
fn main() {
    let fruit = String::from("mango");
    let sale = fruit + " maduro";
    println!("{sale}");

    let a = "pan";
    let b = "queso";
    let lunch = format!("{a} con {b}");
    println!("{lunch}");
}
```

- `+` toma un `String` a la izquierda y un `&str` a la derecha. ¡Ojo! Se **queda** con el `String` de la izquierda: después de `fruit + ...`, `fruit` ya no es válida.
- `format!` funciona como `println!`, pero devuelve un `String` en vez de imprimirlo. No se queda con nada, y con más de dos piezas es mucho más legible.

Para añadir un solo carácter, `push`:

```rust
fn main() {
    let mut tag = String::from("oferta");
    tag.push('!');
    println!("{tag}");
}
```

Fíjate en las comillas: `'!'` con comillas simples es un `char`; `"!"` con dobles es un `&str`.

## Misión

Una pregunta sobre bytes, un hueco y las iniciales de los clientes del mercado.
