---
title: "Diseñar errores"
summary: "Errores de biblioteca y de aplicación: enums con Display, Error y source, #[non_exhaustive], y cuándo un panic es lo correcto."
zone: 12
order: 6
xp: 80
exercises: [errdesign-quiz, source-fill, config-errors]
---

En el Pantano de Errores aprendiste a **usar** `Result`, `?` y tus propios tipos de error. En la cumbre toca **diseñarlos**: decidir qué información lleva un error, quién lo va a leer y qué podrá hacer con él. La respuesta cambia según escribas una biblioteca o una aplicación.

## Bibliotecas: errores que se pueden inspeccionar

Quien usa tu biblioteca necesita **decidir** qué hacer con cada error: reintentar, avisar al usuario, usar un valor por defecto. Para eso, el error tiene que ser un tipo concreto, normalmente un `enum` con una variante por cada causa, que implementa `Debug`, `Display` y `std::error::Error`:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
#[non_exhaustive]
pub enum LoadError {
    Empty,
    BadNumber { line: usize, source: ParseIntError },
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoadError::Empty => write!(f, "the file is empty"),
            LoadError::BadNumber { line, .. } => write!(f, "line {line} is not a number"),
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LoadError::BadNumber { source, .. } => Some(source),
            LoadError::Empty => None,
        }
    }
}

pub fn load_scores(text: &str) -> Result<Vec<u32>, LoadError> {
    if text.trim().is_empty() {
        return Err(LoadError::Empty);
    }
    text.lines()
        .enumerate()
        .map(|(i, line)| line.trim().parse().map_err(|source| LoadError::BadNumber { line: i + 1, source }))
        .collect()
}

fn main() {
    println!("{:?}", load_scores("10\n20"));
    let err = load_scores("10\nveinte").unwrap_err();
    println!("{err}");
    if let Some(cause) = err.source() {
        println!("  causa: {cause}");
    }
}
```

Las piezas importantes:

- **`Display`** es el mensaje para personas: corto, en minúsculas, sin punto final y **sin repetir la causa**, porque la causa se cuenta aparte.
- **`source()`** devuelve el error que provocó este, si lo hay. Así se forma una **cadena** de errores: "line 2 is not a number" → "invalid digit found in string". Quien muestra el error puede recorrerla entera.
- **`#[non_exhaustive]`** obliga a quien haga `match` sobre tu enum fuera de tu crate a poner un brazo `_`. Así puedes añadir variantes en el futuro sin que sea un cambio incompatible (recuerda semver, del taller).
- Las variantes con datos (`line`) dan contexto que una cadena de texto no daría de forma utilizable.

Escribir `Display` y `source` a mano es repetitivo, por eso casi todas las bibliotecas usan el crate **thiserror**, que lo genera con un derive: `#[error("line {line} is not a number")]` encima de cada variante y `#[source]` en el campo de la causa.

## Aplicaciones: errores que se informan

En una aplicación (un binario), casi nunca se hace `match` sobre los errores: se informan y se sale. Lo que importa es que el mensaje explique **qué estabas haciendo** cuando falló. Para eso basta `Box<dyn Error>`, que acepta cualquier error gracias a `?`:

```rust
use std::error::Error;

fn parse_port(text: &str) -> Result<u16, Box<dyn Error>> {
    let port: u16 = text.trim().parse()?;
    if port < 1024 {
        return Err(format!("el puerto {port} está reservado").into());
    }
    Ok(port)
}

fn main() {
    for input in ["8080", "80", "abc"] {
        match parse_port(input) {
            Ok(port) => println!("puerto {port}"),
            Err(e) => println!("error con {input:?}: {e}"),
        }
    }
}
```

El crate **anyhow** es la versión cómoda de esto en aplicaciones: un tipo `anyhow::Error` con `.context("leyendo la configuración")` para añadir capas de contexto a la cadena. Regla práctica de la comunidad: **thiserror en bibliotecas, anyhow en aplicaciones**.

## Un alias para no repetir

Si todas las funciones de tu módulo devuelven el mismo error, un alias de tipo ahorra ruido. La biblioteca estándar lo hace con `std::io::Result<T>`:

```rust
#[derive(Debug)]
pub enum DbError {
    NotFound(u32),
}

pub type Result<T> = std::result::Result<T, DbError>;

pub fn find_user(id: u32) -> Result<&'static str> {
    match id {
        1 => Ok("ferris"),
        _ => Err(DbError::NotFound(id)),
    }
}

fn main() {
    println!("{:?} {:?}", find_user(1), find_user(7));
}
```

## ¿Error o panic?

- **`Result`** para lo que puede pasar aunque el programa esté bien escrito: un archivo que no existe, una entrada del usuario mal formada, la red caída.
- **`panic!`** para lo que significa que **el programa tiene un bug**: un invariante roto, un índice que "no puede" salirse. Un panic dice "esto no debería ser posible; arréglalo".

Una biblioteca no debería hacer panic por una entrada válida de quien la llama. Si una función puede hacer panic (como `slice[i]` o `unwrap`), documéntalo en una sección `# Panics`, y considera ofrecer la versión que devuelve `Option` o `Result` (como `slice.get(i)`). Y en una aplicación, `expect("motivo")` es mejor que `unwrap()`: si algún día salta, el mensaje explica qué creías que nunca pasaría.

## Misión

Una pregunta sobre dónde usar cada estilo, unos huecos en un `source()` y el parser de configuración de la cumbre, con errores bien diseñados.
