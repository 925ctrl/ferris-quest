---
title: "Referencias colgantes"
summary: "Por qué Rust no te deja devolver una referencia a algo que muere."
zone: 2
order: 8
xp: 60
exercises: [dangling-quiz, dangling-fix]
---

Una **referencia colgante** (*dangling reference*) apunta a memoria que ya se liberó. En C es un fallo clásico: el programa lee basura, o algo peor. En Rust **no compila**.

## El intento

Esta función crea un `String` y devuelve una referencia a él:

```rust compile_fail=E0106
fn make_banner() -> &String {
    let banner = String::from("¡Bienvenido!");
    &banner
}

fn main() {
    let b = make_banner();
    println!("{b}");
}
```

Piensa en qué pasaría: `banner` es la dueña del texto. Cuando `make_banner` termina, `banner` sale de su scope y el texto se libera. La referencia devuelta apuntaría a memoria que ya no existe.

El compilador lo detecta. El mensaje habla de un *lifetime* (tiempo de vida): `missing lifetime specifier`. Los lifetimes son la forma en que Rust sigue cuánto vive cada préstamo; los estudiarás a fondo en la Torre de los Traits. De momento basta con la idea: **una referencia nunca puede vivir más que el valor al que apunta**.

## La solución: devolver el valor

Si la función crea el valor, que devuelva el valor, no una referencia. Así la propiedad pasa a quien llama y nada se libera antes de tiempo:

```rust
fn make_banner() -> String {
    String::from("¡Bienvenido!")
}

fn main() {
    let b = make_banner();
    println!("{b}");
}
```

## ¿Y si la función recibe una referencia?

Entonces sí puede devolver una referencia, siempre que apunte a lo que recibió, porque eso vive fuera de la función:

```rust
fn same_text(text: &str) -> &str {
    text
}

fn main() {
    let name = String::from("Ferris");
    let r = same_text(&name);
    println!("{r}");
}
```

Lo que nunca puede hacer es devolver una referencia a una variable **local**, creada dentro de la propia función:

```rust compile_fail=E0515
fn with_title(name: &str) -> &str {
    let titled = format!("Sir {name}");
    &titled
}

fn main() {
    println!("{}", with_title("Ferris"));
}
```

`cannot return reference to local variable titled` ("no se puede devolver una referencia a la variable local titled").

## Misión

Una pregunta y una función que intenta devolver una referencia colgante.
