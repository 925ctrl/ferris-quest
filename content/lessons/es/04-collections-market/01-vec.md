---
title: "Vec"
summary: "Una lista que crece: crear, añadir y leer elementos."
zone: 4
order: 1
xp: 50
exercises: [vec-quiz, vec-fill-push, vec-affordable]
---

Bienvenido al Mercado de Colecciones. Aquí todo va en montones: cestas de fruta, colas de clientes, listas de precios. Para guardar **varios valores del mismo tipo** Rust tiene colecciones, y la más usada es `Vec<T>`, un *vector*: una lista que puede crecer y encoger.

Un array como `[u32; 3]` tiene siempre el mismo tamaño, fijado al compilar. Un `Vec` guarda sus elementos en el heap y puede crecer mientras el programa corre.

## Crear un Vec

Hay dos formas habituales:

```rust
fn main() {
    let empty: Vec<u32> = Vec::new();
    let prices = vec![3, 5, 2];
    println!("{empty:?} {prices:?}");
}
```

- `Vec::new()` crea un vector vacío. Como no tiene elementos, Rust no puede adivinar el tipo y hay que escribirlo: `Vec<u32>`.
- `vec![...]` es una macro que crea un vector con esos elementos. Aquí Rust deduce el tipo solo.

Todos los elementos son del **mismo tipo**: un `Vec<u32>` solo guarda `u32`.

## Añadir con `push`

`push` añade un elemento al final. Como cambia el vector, la variable tiene que ser `mut`:

```rust
fn main() {
    let mut basket = Vec::new();
    basket.push("manzana");
    basket.push("pera");
    basket.push("uva");
    println!("{basket:?} tiene {} frutas", basket.len());
}
```

Aquí no hizo falta escribir el tipo: el primer `push` le dice a Rust que es un `Vec<&str>`. `len()` dice cuántos elementos hay.

## Leer elementos

Igual que con los arrays, los elementos se numeran desde 0. Hay dos formas de leer uno:

```rust
fn main() {
    let prices = vec![3, 5, 2];

    let second = prices[1];
    println!("El segundo cuesta {second}");

    match prices.get(10) {
        Some(price) => println!("El undécimo cuesta {price}"),
        None => println!("No hay undécimo precio"),
    }
}
```

- `prices[1]` da el elemento directamente.
- `prices.get(10)` devuelve un `Option<&u32>`: `Some` con una referencia al elemento, o `None` si esa posición no existe.

¿Por qué dos formas? Porque se portan distinto cuando te sales del vector. Con `[]`, el programa **se detiene con un panic**:

```rust should_panic
fn main() {
    let prices = vec![3, 5, 2];
    let price = prices[10];
    println!("{price}");
}
```

Usa `[]` cuando sepas seguro que la posición existe, y `get` cuando pueda no existir.

## Un Vec es dueño de sus elementos

Un `Vec` sigue las reglas de ownership de siempre: es dueño de lo que guarda, y cuando sale de su scope libera todos sus elementos. Si guardas `String`, el `push` los **mueve** dentro del vector:

```rust compile_fail=E0382
fn main() {
    let mut names = Vec::new();
    let fruit = String::from("mango");
    names.push(fruit);
    println!("{fruit}");
}
```

`fruit` ya no es dueña de nada: el texto ahora pertenece a `names`.

## Funciones que reciben un Vec

Una función que solo necesita **leer** la lista recibe un slice, `&[T]`, igual que en el Bosque del Ownership. Un `&Vec<T>` se convierte solo en `&[T]`, así que la misma función sirve para vectores y arrays:

```rust
fn total(prices: &[u32]) -> u32 {
    let mut sum = 0;
    for price in prices {
        sum += price;
    }
    sum
}

fn main() {
    let prices = vec![3, 5, 2];
    println!("Total: {}", total(&prices));
    println!("Total: {}", total(&[1, 1]));
}
```

Y una función que **crea** una lista nueva la devuelve como `Vec<T>`.

## Misión

Una pregunta, un hueco y una función que llena un vector con lo que te puedes permitir.
