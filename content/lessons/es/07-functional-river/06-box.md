---
title: "Box<T>"
summary: "Guardar en el heap, tipos recursivos y Drop."
zone: 7
order: 6
xp: 70
exercises: [box-quiz, box-fill, box-expr]
---

Hemos llegado a la parte del río donde el agua se vuelve profunda: los **smart pointers**, punteros inteligentes. Un puntero es un valor que dice dónde está otro valor. Una referencia `&` es el puntero más simple. Un smart pointer es un puntero que además **es dueño** de lo que apunta y hace algo extra. Ya usas dos sin saberlo: `String` y `Vec` son smart pointers a datos en el heap.

El más sencillo es `Box<T>`.

## Una caja en el heap

`Box::new(valor)` guarda el valor en el heap. En el stack solo queda la caja, un puntero de tamaño fijo:

```rust
fn main() {
    let depth = Box::new(40);
    println!("{}", depth); // 40
    println!("{}", *depth + 2); // 42
}
```

Con `*` llegas al valor de dentro, igual que con una referencia. Muchas veces ni hace falta: `println!` y las llamadas a métodos lo hacen solos. Cuando la caja sale de su ámbito, se libera también lo que hay en el heap.

Guardar un número en el heap no tiene mucho sentido. `Box` sirve sobre todo para tres cosas:

1. **Trait objects**: el `Box<dyn Trait>` de la Torre, para mezclar tipos.
2. **Tipos recursivos**: tipos que se contienen a sí mismos.
3. Mover un valor muy grande sin copiarlo: se mueve solo la caja.

## Tipos recursivos

Una lista de paradas del río: cada parada tiene un nombre y "el resto de la lista":

```rust compile_fail=E0072
enum Route {
    Stop(String, Route),
    End,
}

fn main() {
    let _r = Route::End;
}
```

El compilador no puede calcular el tamaño de `Route`: una `Route` contiene una `Route`, que contiene una `Route`... infinitamente. Con una caja, el tamaño queda fijo: un `Stop` es un `String` más un puntero.

```rust
enum Route {
    Stop(String, Box<Route>),
    End,
}

fn count(route: &Route) -> u32 {
    match route {
        Route::Stop(_, rest) => 1 + count(rest),
        Route::End => 0,
    }
}

fn names(route: &Route) -> String {
    match route {
        Route::Stop(name, rest) => format!("{name} -> {}", names(rest)),
        Route::End => String::from("fin"),
    }
}

fn main() {
    let route = Route::Stop(
        String::from("Molino"),
        Box::new(Route::Stop(String::from("Puente"), Box::new(Route::End))),
    );
    println!("{} paradas: {}", count(&route), names(&route));
}
```

Imprime `2 paradas: Molino -> Puente -> fin`. Las funciones sobre tipos recursivos suelen ser recursivas también: tratan un caso y se llaman a sí mismas con el resto. En `count(rest)`, `rest` es un `&Box<Route>`, y Rust lo convierte solo en `&Route`.

El mismo truco sirve para árboles, como una expresión matemática donde cada operación tiene dos lados:

```rust
enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> i64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
    }
}

fn main() {
    // 2 + 3 * 4
    let e = Expr::Add(
        Box::new(Expr::Num(2)),
        Box::new(Expr::Mul(Box::new(Expr::Num(3)), Box::new(Expr::Num(4)))),
    );
    println!("{}", eval(&e)); // 14
}
```

## `Drop`: limpiar al final

Cuando un valor sale de su ámbito, Rust llama a su método `drop`, del trait `Drop`. Así `Box`, `String` y `Vec` liberan su memoria. Puedes implementarlo para ver cuándo ocurre:

```rust
struct Raft {
    name: String,
}

impl Drop for Raft {
    fn drop(&mut self) {
        println!("La balsa {} se hunde", self.name);
    }
}

fn main() {
    let _a = Raft { name: String::from("Ana") };
    {
        let _b = Raft { name: String::from("Leo") };
        println!("Leo navega");
    }
    println!("Ana sigue navegando");
}
```

Imprime "Leo navega", "La balsa Leo se hunde", "Ana sigue navegando" y, al terminar `main`, "La balsa Ana se hunde". Nunca hace falta llamar a `drop` a mano: Rust lo hace por ti, siempre, en el momento justo.

## Misión

Una pregunta, dos huecos y una calculadora con forma de árbol.
