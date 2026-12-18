---
title: "Macros procedurales"
summary: "Las macros que son programas: derive, atributos y macros tipo función que reciben y devuelven un TokenStream."
zone: 11
order: 4
xp: 80
exercises: [proc-quiz, proc-kind-quiz, proc-fill]
---

Cada vez que escribes `#[derive(Debug)]` estás usando una **macro procedural**. A diferencia de `macro_rules!`, que compara patrones, una macro procedural es una **función de Rust normal** que se ejecuta mientras compilas: recibe el código como una lista de tokens y devuelve otra lista de tokens. Dentro puede hacer cualquier cosa que haga un programa: recorrer, contar, decidir.

## Los tres tipos

| Tipo | Se usa así | Recibe |
| --- | --- | --- |
| *derive* | `#[derive(Hello)] struct Ferris;` | el struct o enum; **añade** código detrás |
| de atributo | `#[route(GET, "/")] fn index() {}` | los argumentos del atributo y el item; lo **reemplaza** |
| tipo función | `sql!(SELECT * FROM users)` | lo que hay entre paréntesis; lo **reemplaza** |

Los derives que usas a diario (`Debug`, `Clone`, `Serialize` de serde...) son del primer tipo. Muchos frameworks web usan atributos para declarar rutas, y `#[tokio::main]`, que viste en la ciudadela, también es una macro de atributo.

## Un crate aparte

Una macro procedural tiene que vivir en **su propio crate**, de un tipo especial. En su `Cargo.toml`:

```toml
[lib]
proc-macro = true
```

Ese crate se compila primero, para que el compilador pueda **ejecutarlo** mientras compila los crates que lo usan. Por eso una macro procedural no se puede usar dentro del mismo crate que la define, y por eso los ejemplos de esta lección muestran su uso en la documentación, con `///`: es exactamente como lo hacen los crates de verdad, y `cargo test` ejecuta esos ejemplos.

## TokenStream: código como datos

El crate `proc_macro`, que viene con el compilador, da el tipo `TokenStream`: una secuencia de `TokenTree`, cada uno de los cuales es un identificador (`Ident`), un signo (`Punct`), un literal (`Literal`) o un grupo entre paréntesis, corchetes o llaves (`Group`).

Esta es la macro procedural más sencilla: una macro tipo función que genera una función:

```rust
//! ```
//! use answers::make_answer;
//!
//! make_answer!();
//!
//! assert_eq!(answer(), 42);
//! ```
use proc_macro::TokenStream;

/// Generates `fn answer() -> u32` that returns 42.
#[proc_macro]
pub fn make_answer(_input: TokenStream) -> TokenStream {
    "fn answer() -> u32 { 42 }".parse().unwrap()
}
```

- `#[proc_macro]` marca una macro tipo función; su nombre es el de la función, `make_answer`.
- `.parse()` convierte un texto en un `TokenStream`. Es la forma más simple de generar código; si el texto no es Rust válido, el `unwrap` falla y el error aparece **al compilar** el crate que usa la macro.

## Una macro derive a mano

Un derive recibe el item entero (`struct Ferris;`) y devuelve código **extra** que se añade detrás. Esta busca el nombre del tipo, que es el identificador que va justo después de `struct` o `enum`:

```rust
//! ```
//! use greeting::Hello;
//!
//! #[derive(Hello)]
//! struct Ferris;
//!
//! #[derive(Hello)]
//! enum Slime {
//!     Green,
//! }
//!
//! assert_eq!(Ferris::hello(), "¡Hola, soy Ferris!");
//! assert_eq!(Slime::hello(), "¡Hola, soy Slime!");
//! let _ = Slime::Green;
//! ```
use proc_macro::{TokenStream, TokenTree};

/// Adds `fn hello() -> &'static str` to a struct or enum.
#[proc_macro_derive(Hello)]
pub fn derive_hello(input: TokenStream) -> TokenStream {
    let mut tokens = input.into_iter();
    let mut name = None;
    while let Some(token) = tokens.next() {
        if let TokenTree::Ident(word) = &token {
            if word.to_string() == "struct" || word.to_string() == "enum" {
                name = tokens.next().map(|t| t.to_string());
                break;
            }
        }
    }
    let name = name.expect("#[derive(Hello)] only works on a struct or an enum");
    format!("impl {name} {{ pub fn hello() -> &'static str {{ \"¡Hola, soy {name}!\" }} }}")
        .parse()
        .unwrap()
}
```

- `#[proc_macro_derive(Hello)]` registra el derive con el nombre `Hello`.
- El bucle salta los atributos y la visibilidad (`pub`) que puedan ir antes, hasta encontrar `struct` o `enum`.
- Un `panic!` (o un `expect`) dentro de una macro procedural se convierte en un **error de compilación** para quien la usa, con ese mensaje.

## Una macro de atributo

Una macro de atributo recibe dos `TokenStream`: los argumentos del atributo y el item marcado. Lo que devuelve **reemplaza** al item, así que normalmente lo devuelve junto con algo más. Esta deja la función intacta y añade una constante con sus argumentos:

```rust
//! ```
//! use routes::route;
//!
//! #[route(GET, "/mazmorra")]
//! fn dungeon() -> &'static str {
//!     "bienvenido"
//! }
//!
//! assert_eq!(ROUTE, "GET, \"/mazmorra\"");
//! assert_eq!(dungeon(), "bienvenido");
//! ```
use proc_macro::TokenStream;

/// Keeps the item and adds `const ROUTE: &str` with the attribute's arguments.
#[proc_macro_attribute]
pub fn route(args: TokenStream, item: TokenStream) -> TokenStream {
    let route = format!("const ROUTE: &str = {:?};", args.to_string());
    let mut output: TokenStream = route.parse().unwrap();
    output.extend(item);
    output
}
```

`args.to_string()` convierte los tokens otra vez en texto (el compilador decide los espacios, así que no confíes en ellos para nada importante), y `{:?}` lo escribe como un literal de texto con sus comillas escapadas.

## syn y quote

Procesar tokens a mano, como aquí, sirve para entender qué pasa, pero en proyectos reales casi todo el mundo usa dos crates:

- **syn** convierte el `TokenStream` en un árbol con tipos: `DeriveInput` te da directamente el nombre, los campos, los genéricos.
- **quote** genera código con una sintaxis parecida a `macro_rules!`: `quote! { impl #name { ... } }`.

Con ellos, el derive de esta lección son cinco líneas y funciona también con genéricos. Si algún día escribes un derive para tu crate, empieza por ahí.

## ¿Cuándo escribir una?

Las macros procedurales son la herramienta más potente y la más cara: un crate más, compilación más lenta y errores más difíciles de leer. Úsalas cuando de verdad ahorren mucho código repetido a quien usa tu biblioteca, como hace serde con `#[derive(Serialize)]`. Para todo lo demás, una función, un trait o un `macro_rules!` suelen bastar.

## Misión

Dos preguntas sobre los tipos de macros procedurales y unos huecos en un derive.
