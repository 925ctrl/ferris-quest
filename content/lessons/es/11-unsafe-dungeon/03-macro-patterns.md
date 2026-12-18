---
title: "Recursión, higiene y exportación"
summary: "Macros que se llaman a sí mismas, por qué sus variables no chocan con las tuyas y cómo compartirlas entre crates."
zone: 11
order: 3
xp: 80
exercises: [hygiene-quiz, macro-order, macro-count]
---

Ya sabes escribir macros con reglas y repeticiones. En esta lección verás tres ideas que aparecen en casi todas las macros de verdad: la **recursión**, la **higiene** y cómo **exportarlas** para que otros crates las usen.

## Macros recursivas

Una macro puede invocarse a sí misma en su resultado. Igual que con una función recursiva, hace falta un **caso base** que pare. Esta cuenta cuántos tokens recibe:

```rust
macro_rules! count {
    () => {
        0usize
    };
    ($head:tt $($rest:tt)*) => {
        1usize + count!($($rest)*)
    };
}

fn main() {
    println!("{}", count!(espada escudo poción)); // 3
    const SLOTS: usize = count!(a b c d);
    println!("{SLOTS}");
}
```

`count!(espada escudo poción)` separa el primer token (`$head`) del resto y se llama con el resto: `1 + count!(escudo poción)`, luego `1 + 1 + count!(poción)` y por fin `1 + 1 + 1 + 0`. Como todo se resuelve al compilar, el resultado sirve incluso para una `const`.

`tt` es el fragmento más flexible: un solo token (`espada`, `+`, `42`) o un grupo completo entre `()`, `[]` o `{}`. Las macros que recorren su entrada token a token, como esta, se llaman *tt munchers*.

Con recursión también puedes procesar listas de expresiones de una en una:

```rust
macro_rules! min_of {
    ($x:expr) => { $x };
    ($x:expr, $($rest:expr),+) => {{
        let first = $x;
        let rest = min_of!($($rest),+);
        if first < rest { first } else { rest }
    }};
}

fn main() {
    println!("{}", min_of!(8, 3, 5, 9)); // 3
}
```

El compilador limita la profundidad de recursión (128 niveles por defecto), así que no es para listas enormes.

## Higiene: las variables de la macro son suyas

¿Qué pasa si una macro declara una variable que se llama igual que una tuya?

```rust
macro_rules! add_bonus {
    ($score:expr) => {{
        let bonus = 10;
        $score + bonus
    }};
}

fn main() {
    let bonus = 1000;
    let score = add_bonus!(bonus);
    println!("{score}"); // 1010: el `bonus` de fuera es 1000, el de dentro es 10
}
```

No chocan. Las macros de Rust son **higiénicas**: una variable creada dentro de la macro vive en su propio "espacio" y no puede tapar ni leer las variables de quien la llama. `$score` es `bonus` de `main` (vale 1000) y el `bonus` de la macro vale 10.

La consecuencia contraria: una macro **no puede** inventarse una variable que tú luego uses. Si quieres que cree una variable con nombre, pásale el nombre como `ident`:

```rust
macro_rules! make_counter {
    ($name:ident) => {
        let mut $name = 0;
    };
}

fn main() {
    make_counter!(steps);
    steps += 3;
    println!("{steps}");
}
```

Ahora `steps` lo escribiste tú, así que es tuyo y puedes usarlo después.

La higiene de `macro_rules!` se aplica a variables locales y etiquetas de bucles. Los items (funciones, tipos, constantes) que genera una macro sí son visibles por su nombre, como viste con `ranks!` en la lección anterior.

## Exportar macros

Por defecto una macro solo existe desde su definición hasta el final del módulo, y en sus módulos hijos. Para usarla desde otros crates, se marca con `#[macro_export]`: queda en la **raíz** del crate, y otros la importan como cualquier item, `use my_crate::bag;`.

Dentro de una macro exportada hay un detalle: el código que genera se expande en el crate **de quien la usa**, donde tus funciones no están en el ámbito. Por eso se usa `$crate`, que siempre significa "el crate donde se definió la macro":

```rust
pub mod potions {
    pub fn brew(name: &str) -> String {
        format!("poción de {name}")
    }
}

#[macro_export]
macro_rules! brew {
    ($name:expr) => {
        $crate::potions::brew($name)
    };
}
```

Por la misma razón, las macros de las bibliotecas usan rutas completas como `::std::collections::HashMap` en vez de confiar en que quien la llama haya hecho `use`.

## Ver lo que genera una macro

Cuando una macro no hace lo que esperas, lo más útil es ver su expansión. La herramienta `cargo expand` (se instala con `cargo install cargo-expand`) imprime tu código con todas las macros expandidas. Y si tu macro necesita rechazar una entrada, puede producir `compile_error!("mensaje")` en una regla para dar un error claro.

## Misión

Una pregunta sobre higiene, una macro recursiva para ordenar y tu propio `count!` y `max_all!`.
