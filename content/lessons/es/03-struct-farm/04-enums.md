---
title: "Enums"
summary: "Un tipo que es una cosa u otra: las variantes."
zone: 3
order: 4
xp: 50
exercises: [enum-quiz, enum-fill-variant, enum-season]
---

Un struct dice "esto tiene **A y B y C**". Un **enum** (enumeración) dice "esto es **A o B o C**". Cada opción es una **variante**.

```rust
#[derive(Debug)]
enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

fn main() {
    let now = Season::Autumn;
    println!("Estamos en {now:?}");
    let year = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];
    println!("El año tiene {} estaciones", year.len());
}
```

Las variantes se escriben con `NombreDelEnum::Variante`. (El array `year` guarda las cuatro: todas son del mismo tipo, `Season`.) Un valor de tipo `Season` es siempre **exactamente una** de las cuatro, nunca otra cosa: no existe una estación "vacía" ni una quinta estación por error.

## Comparar variantes

Con `#[derive(PartialEq)]` puedes comparar con `==`:

```rust
#[derive(PartialEq)]
enum Weather {
    Sunny,
    Rainy,
}

fn needs_watering(weather: Weather) -> bool {
    weather == Weather::Sunny
}

fn main() {
    println!("¿Regar? {}", needs_watering(Weather::Sunny));
    println!("¿Regar? {}", needs_watering(Weather::Rainy));
}
```

## Enums en structs

Los enums se combinan con structs. Cada animal de la granja tiene una especie, que es una de unas pocas posibles:

```rust
#[derive(Debug)]
enum Species {
    Cow,
    Chicken,
    Sheep,
}

#[derive(Debug)]
struct Animal {
    name: String,
    species: Species,
}

fn main() {
    let animal = Animal {
        name: String::from("Clotilde"),
        species: Species::Chicken,
    };
    println!("{} es de la especie {:?}", animal.name, animal.species);
    println!("Otras especies: {:?} y {:?}", Species::Cow, Species::Sheep);
}
```

Usar un enum en vez de un `String` como `"gallina"` evita errores tontos: con un texto, nada impide escribir `"galina"`. Con el enum, el compilador solo acepta las variantes que existen.

## Métodos en enums

Igual que los structs, los enums pueden tener un bloque `impl`. Para decidir qué hacer según la variante hace falta `match`, que verás a fondo en dos lecciones. Aquí tienes un adelanto:

```rust
#[derive(Debug)]
enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    fn next(&self) -> Season {
        match self {
            Season::Spring => Season::Summer,
            Season::Summer => Season::Autumn,
            Season::Autumn => Season::Winter,
            Season::Winter => Season::Spring,
        }
    }
}

fn main() {
    let now = Season::Winter;
    println!("Después de {:?} llega {:?}", now, now.next());
}
```

Cada línea `Variante => valor` es un **brazo** (*arm*): si `self` es esa variante, el `match` vale lo que hay a la derecha de `=>`.

## Misión

Una pregunta, una variante para completar y tu primer `match` sobre las estaciones.
