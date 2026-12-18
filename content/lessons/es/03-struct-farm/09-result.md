---
title: "Result"
summary: "Operaciones que pueden fallar: Ok o Err."
zone: 3
order: 9
xp: 70
exercises: [result-quiz, result-fill-err, result-sell]
---

`Option` sirve cuando un valor puede faltar. Pero cuando una operación **falla**, normalmente quieres saber **por qué**. Para eso existe otro enum de la biblioteca estándar:

```rust
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- `Ok(valor)`: todo fue bien, y aquí está el resultado (de tipo `T`).
- `Err(error)`: algo falló, y aquí está la explicación (de tipo `E`).

Igual que con `Option`, `Result`, `Ok` y `Err` están siempre disponibles.

```rust
fn buy_seeds(coins: u32, price: u32) -> Result<u32, String> {
    if coins >= price {
        Ok(coins - price)
    } else {
        Err(format!("Te faltan {} monedas", price - coins))
    }
}

fn main() {
    println!("{:?}", buy_seeds(50, 20));
    println!("{:?}", buy_seeds(10, 20));
}
```

Imprime `Ok(30)` y `Err("Te faltan 10 monedas")`.

## Tratar los dos casos

Como cualquier enum, se lee con `match`:

```rust
fn buy_seeds(coins: u32, price: u32) -> Result<u32, String> {
    if coins >= price {
        Ok(coins - price)
    } else {
        Err(format!("Te faltan {} monedas", price - coins))
    }
}

fn main() {
    match buy_seeds(10, 20) {
        Ok(left) => println!("Compradas. Te quedan {left} monedas"),
        Err(reason) => println!("No se pudo: {reason}"),
    }
}
```

## Errores como enums

Un `String` como error vale para empezar, pero quien llama a la función no puede **decidir** nada mirando un texto. Es mejor que el error sea un enum con un caso por cada forma de fallar:

```rust
#[derive(Debug, PartialEq)]
enum ShopError {
    NotEnoughCoins,
    OutOfStock,
}

fn buy(coins: u32, stock: u32) -> Result<u32, ShopError> {
    if stock == 0 {
        return Err(ShopError::OutOfStock);
    }
    if coins < 10 {
        return Err(ShopError::NotEnoughCoins);
    }
    Ok(coins - 10)
}

fn main() {
    println!("{:?}", buy(50, 3));
    println!("{:?}", buy(5, 3));
    println!("{:?}", buy(50, 0));
}
```

## Convertir textos en números

Muchas funciones de la biblioteca estándar devuelven `Result`. Por ejemplo, `parse` convierte un texto en un número, y puede fallar si el texto no es un número:

```rust
fn main() {
    let good: Result<u32, _> = "42".parse();
    let bad: Result<u32, _> = "cuarenta".parse::<u32>();
    println!("{good:?}");
    println!("{}", bad.is_err());
}
```

(El `_` le pide a Rust que deduzca el tipo del error. Y `parse::<u32>()` es otra forma de decirle a qué tipo convertir.)

`unwrap_or`, `map`, `is_ok` e `is_err` funcionan igual que en `Option`. En el Pantano de Errores aprenderás el operador `?`, que hace que pasar errores hacia arriba sea muy cómodo.

## Misión

Una pregunta, un hueco y una tienda que rechaza las ventas imposibles.
