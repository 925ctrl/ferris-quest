---
title: "if let y let else"
summary: "Atajos para cuando solo te importa un caso."
zone: 3
order: 8
xp: 60
exercises: [if-let-quiz, if-let-fill, let-else-feed]
---

A veces solo te importa **un** patrón y el resto te da igual. Con `match` tendrías que escribir un brazo `_ => {}` vacío:

```rust
fn main() {
    let basket: Option<u32> = Some(3);
    match basket {
        Some(n) => println!("La cesta tiene {n} manzanas"),
        _ => {}
    }
}
```

## `if let`

`if let` hace lo mismo en menos líneas: "si el valor encaja con este patrón, ejecuta esto".

```rust
fn main() {
    let basket: Option<u32> = Some(3);
    if let Some(n) = basket {
        println!("La cesta tiene {n} manzanas");
    }
}
```

Fíjate en el orden: primero el **patrón** (`Some(n)`), después `=` y el **valor** (`basket`). Puedes añadir un `else` para el resto de casos:

```rust
enum Field {
    Empty,
    Planted(String),
}

fn check(field: Field) {
    if let Field::Planted(crop) = field {
        println!("Aquí crece {crop}");
    } else {
        println!("Campo libre para plantar");
    }
}

fn main() {
    check(Field::Planted(String::from("calabaza")));
    check(Field::Empty);
}
```

El precio de la brevedad: `if let` no comprueba que cubras todos los casos. Si cada variante necesita algo distinto, mejor `match`.

## `let else`

El caso contrario también es muy común: necesitas el valor para seguir, y si no está, sales de la función. `let ... else` desempaqueta el valor o ejecuta el `else`, que **tiene que salir** (con `return`, por ejemplo):

```rust
fn feed(food: Option<u32>) -> String {
    let Some(kilos) = food else {
        return String::from("No hay comida");
    };
    format!("Los animales comen {kilos} kg")
}

fn main() {
    println!("{}", feed(Some(5)));
    println!("{}", feed(None));
}
```

Después del `let else`, `kilos` es un `u32` normal, disponible para el resto de la función. Así el camino feliz se queda a la izquierda, sin anidar.

## `while let`

Por último, `while let` repite un bucle mientras el patrón encaje. Por ejemplo, `pop()` saca el último elemento de una lista y devuelve `None` cuando ya no queda nada:

```rust
fn main() {
    let mut eggs = vec!["blanco", "marrón", "dorado"];
    while let Some(egg) = eggs.pop() {
        println!("Recoges un huevo {egg}");
    }
}
```

(`vec![...]` crea una lista que puede crecer, un `Vec`. Lo verás a fondo en el Mercado de Colecciones.)

## Misión

Una pregunta, un hueco y una función que usa `let else` para dar de comer al ganado.
