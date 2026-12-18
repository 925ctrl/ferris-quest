---
title: "macro_rules!"
summary: "Qué es una macro, en qué se diferencia de una función y cómo escribir las tuyas con macro_rules!."
zone: 11
order: 1
xp: 80
exercises: [macro-quiz, macro-fill, macro-spells]
---

Bienvenido a la Mazmorra Unsafe, la zona más profunda del mapa. Aquí Rust te enseña sus herramientas más poderosas: las que escriben código por ti (las **macros**) y las que te dejan saltarte las comprobaciones del compilador (**unsafe**). Empezamos por las macros.

Llevas usándolas desde el primer día: `println!`, `vec!`, `format!`, `assert_eq!`. El `!` delata que no son funciones. Una macro es código que **escribe código**: el compilador la expande antes de comprobar tipos, y lo que queda es Rust normal.

## ¿Por qué no una función?

Una función recibe valores; una macro recibe **trozos de código**. Eso le permite cosas que una función no puede hacer:

- Aceptar un número variable de argumentos: `println!("{} y {}", a, b)`.
- Generar definiciones enteras: structs, `impl`, funciones.
- Ver el código tal como lo escribiste: `assert_eq!` puede imprimir la expresión que falló.

El precio: las macros son más difíciles de leer, de escribir y de depurar. La regla de oro es **usar una función siempre que baste**, y una macro solo cuando no.

## Tu primera macro

Las macros declarativas se escriben con `macro_rules!`. Cada regla tiene un **patrón** a la izquierda de `=>` y lo que produce a la derecha:

```rust
macro_rules! greet {
    () => {
        println!("¡Hola desde la mazmorra!")
    };
    ($name:expr) => {
        println!("¡Hola, {}!", $name)
    };
}

fn main() {
    greet!();
    greet!("Ferris");
    let hero = String::from("aventurera");
    greet!(hero);
}
```

Lo nuevo:

- `greet!()` encaja con la primera regla (sin nada) y `greet!("Ferris")` con la segunda. Se prueban en orden, de arriba abajo, y gana la primera que encaja.
- `$name:expr` captura una **expresión** y la llama `$name`. `expr` es un *fragment specifier*: dice qué clase de código se acepta.
- Las reglas se separan con `;`.
- Puedes invocar una macro con `()`, `[]` o `{}`: `vec![1, 2]` y `vec!(1, 2)` son lo mismo. Por costumbre se usan corchetes para colecciones y paréntesis para lo demás.

## Los fragmentos más comunes

| Fragmento | Captura | Ejemplo |
| --- | --- | --- |
| `expr` | una expresión | `2 + 3`, `hero.len()` |
| `ident` | un nombre | `count`, `Player` |
| `ty` | un tipo | `u32`, `Vec<String>` |
| `literal` | un literal | `42`, `"hola"` |
| `block` | un bloque `{ ... }` | `{ x + 1 }` |
| `tt` | un *token tree*: un token o un grupo entre paréntesis | cualquier cosa |

Con `ident` y `ty` una macro puede **crear** cosas con el nombre que le pases:

```rust
macro_rules! getter {
    ($field:ident: $ty:ty) => {
        fn $field(&self) -> $ty {
            self.$field
        }
    };
}

struct Monster {
    hp: u32,
    level: u8,
}

impl Monster {
    getter!(hp: u32);
    getter!(level: u8);
}

fn main() {
    let slime = Monster { hp: 30, level: 2 };
    println!("vida {} · nivel {}", slime.hp(), slime.level());
}
```

Cada `getter!` se convierte en un método entero. Sin la macro tendrías que escribirlos todos a mano.

## La expansión es sustitución de código

Una macro pega el código que captura tal cual, y eso tiene una consecuencia importante: si usas `$x` dos veces, la expresión **se evalúa dos veces**:

```rust
macro_rules! double_bad {
    ($x:expr) => {
        $x + $x
    };
}

macro_rules! double {
    ($x:expr) => {{
        let value = $x;
        value + value
    }};
}

fn roll() -> u32 {
    println!("  (tirando el dado)");
    3
}

fn main() {
    println!("mala: {}", double_bad!(roll())); // tira el dado dos veces
    println!("buena: {}", double!(roll())); // lo tira una vez
}
```

Fíjate en las **dobles llaves** de `double`: las de fuera son de la regla y las de dentro forman un bloque, que es una sola expresión con su propia variable `value`. Es el truco habitual para evaluar cada argumento una sola vez.

Y no te preocupes por la precedencia: `$x:expr` se comporta como si llevara paréntesis, así que `double!(1 + 2)` da 6, no 5.

## Dónde se puede usar

Una macro tiene que estar definida **antes** (más arriba en el archivo) de donde la usas. Puede aparecer donde haya una expresión, una sentencia, un item (como una función) o un patrón, según lo que produzca. En la lección 3 verás cómo compartirlas entre módulos y crates.

## Misión

Una pregunta, unos huecos para completar una macro y tus primeros hechizos: macros que evalúan cada argumento una sola vez.
