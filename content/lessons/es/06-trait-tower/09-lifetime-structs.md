---
title: "Lifetimes en structs"
summary: "Structs que guardan referencias, las reglas de elisión y 'static."
zone: 6
order: 9
xp: 80
exercises: [lstruct-quiz, lstruct-fill, lstruct-scroll]
---

Hasta ahora tus structs eran **dueños** de sus datos: `String`, `Vec`, números. Pero un struct también puede guardar una referencia, una "ventana" a un texto que vive en otro sitio. Entonces Rust necesita saber que el struct no vivirá más que ese texto.

## Un struct con una referencia

```rust
struct Excerpt<'a> {
    part: &'a str,
}

fn main() {
    let scroll = String::from("Había una vez un pantano. Allí vivía una rana.");
    let first = scroll.split('.').next().unwrap_or("");
    let quote = Excerpt { part: first };
    println!("«{}»", quote.part);
}
```

`Excerpt<'a>` se lee "un `Excerpt` que no puede vivir más que `'a`, el tiempo de la referencia que guarda". El lifetime se declara como un genérico y se usa en el campo.

Si el texto desaparece antes que el struct, el compilador lo detecta:

```rust compile_fail=E0597
struct Excerpt<'a> {
    part: &'a str,
}

fn main() {
    let quote;
    {
        let scroll = String::from("Había una vez un pantano.");
        quote = Excerpt { part: &scroll };
    }
    println!("{}", quote.part);
}
```

## Métodos: `impl<'a>`

Como con los genéricos, el `impl` declara el lifetime. Un ejemplo útil: un lector que va sacando palabras de un texto sin copiar nada:

```rust
struct Reader<'a> {
    rest: &'a str,
}

impl<'a> Reader<'a> {
    fn new(text: &'a str) -> Self {
        Reader { rest: text }
    }

    fn next_word(&mut self) -> Option<&'a str> {
        let text = self.rest.trim_start();
        if text.is_empty() {
            return None;
        }
        let end = text.find(' ').unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        self.rest = rest;
        Some(word)
    }
}

fn main() {
    let text = String::from("  croac  dijo la rana ");
    let mut reader = Reader::new(&text);
    while let Some(word) = reader.next_word() {
        println!("[{word}]");
    }
}
```

`find(' ')` da la posición del primer espacio (o `None`), y `split_at(n)` parte el texto en dos en esa posición. Fíjate en el tipo de retorno de `next_word`: `Option<&'a str>`. Las palabras salen del **texto original**, no del lector, así que siguen siendo válidas aunque el `Reader` desaparezca.

## Las reglas de elisión

¿Por qué casi nunca escribes lifetimes? Porque el compilador aplica tres reglas para ponerlos él:

1. Cada referencia de los parámetros recibe su propio lifetime.
2. Si hay **exactamente una** referencia de entrada, su lifetime pasa a todas las referencias de salida.
3. Si un método recibe `&self` o `&mut self`, el lifetime de `self` pasa a las salidas.

Si tras las tres reglas sigue habiendo una salida sin lifetime, tienes que escribirlo tú. Por eso `fn first_word(s: &str) -> &str` funciona (regla 2) y `longest(x: &str, y: &str) -> &str` no (dos entradas, ninguna es `self`).

La regla 3 explica por qué en `next_word` hay que escribir `&'a str`: sin él, la palabra quedaría atada al préstamo de `self`, el lector, en vez de al texto.

## `'static`

Hay un lifetime especial: `'static`, "vive todo el programa". Los textos escritos entre comillas en tu código son `&'static str`, porque están guardados dentro del propio programa:

```rust
fn greeting() -> &'static str {
    "¡Bienvenido a la torre!"
}

fn main() {
    println!("{}", greeting());
}
```

Si un día el compilador te sugiere añadir `'static` para arreglar un error de lifetimes, desconfía: casi siempre la solución de verdad es devolver un valor con dueño (`String`) o reorganizar quién vive más.

## ¿Referencias o dueños?

Guardar referencias en structs es potente pero ata el struct al dato. Una buena regla:

- Struct de larga vida (un jugador, un inventario): campos con dueño, como `String`.
- Vista rápida sobre datos que ya existen (un lector, un trozo de texto): referencias con lifetime.

## Misión

Una pregunta, dos huecos y un pergamino que se lee sin copiar ni una letra.
