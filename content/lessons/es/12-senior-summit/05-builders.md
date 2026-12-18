---
title: "Newtypes, builders y typestate"
summary: "Que el compilador vigile por ti: tipos envoltorio para no mezclar valores, builders para configurar y estados en el tipo."
zone: 12
order: 5
xp: 80
exercises: [newtype-quiz, typestate-fill, builder-request]
---

La mejor API es la que **no se puede usar mal**. Si un error de uso se puede convertir en un error de compilación, quien use tu código lo descubre al escribirlo, no en producción. Tres patrones hacen casi todo el trabajo: los *newtypes*, los *builders* y el *typestate*.

## Newtypes: no mezclar peras con manzanas

¿Qué hace `fn transfer(from: u32, to: u32, amount: u32)`? Nada impide llamarla con los argumentos cambiados de sitio, y compilará. Un **newtype** es un struct de un solo campo que da un tipo distinto a cada significado:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct AccountId(u32);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coins(u32);

fn transfer(from: AccountId, to: AccountId, amount: Coins) -> String {
    format!("{} monedas de {} a {}", amount.0, from.0, to.0)
}

fn main() {
    let alice = AccountId(1);
    let bob = AccountId(2);
    println!("{}", transfer(alice, bob, Coins(50)));
    // transfer(alice, Coins(50), bob) would not compile
}
```

En memoria, `AccountId` ocupa exactamente lo mismo que un `u32`: el newtype no cuesta nada al ejecutar. Y te permite implementar traits a tu manera (un `Display` con unidades, por ejemplo) o restringir operaciones: si `Coins` no implementa `Mul`, nadie puede multiplicar monedas por monedas por accidente.

## Newtypes que validan

Un newtype con el campo **privado** y un constructor que comprueba garantiza que todo valor del tipo es válido. Es el lema *parse, don't validate*: compruebas una vez, en la frontera, y a partir de ahí el tipo lo dice todo:

```rust
mod user {
    #[derive(Debug)]
    pub struct Username(String);

    impl Username {
        pub fn parse(text: &str) -> Result<Username, String> {
            let ok = (3..=16).contains(&text.len()) && text.chars().all(|c| c.is_ascii_alphanumeric());
            if ok { Ok(Username(text.to_string())) } else { Err(format!("nombre no válido: {text:?}")) }
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

use user::Username;

fn greet(name: &Username) -> String {
    format!("hola, {}", name.as_str()) // no need to check again
}

fn main() {
    let ferris = Username::parse("ferris").unwrap();
    println!("{}", greet(&ferris));
    println!("{:?}", Username::parse("no vale!"));
}
```

Como el campo es privado, fuera del módulo `user` la única forma de crear un `Username` es `parse`. `greet` no necesita volver a comprobar nada.

## Builders: muchas opciones, una llamada legible

Un constructor con siete argumentos es ilegible, y la mitad suelen ser opcionales. El patrón **builder** separa la configuración de la construcción: un tipo auxiliar acumula las opciones con métodos encadenables y `build()` crea el valor final:

```rust
#[derive(Debug)]
struct Server {
    host: String,
    port: u16,
    workers: usize,
}

struct ServerBuilder {
    host: String,
    port: u16,
    workers: usize,
}

impl Server {
    fn builder(host: impl Into<String>) -> ServerBuilder {
        ServerBuilder { host: host.into(), port: 8080, workers: 4 }
    }
}

impl ServerBuilder {
    fn port(mut self, port: u16) -> ServerBuilder {
        self.port = port;
        self
    }

    fn workers(mut self, workers: usize) -> ServerBuilder {
        self.workers = workers;
        self
    }

    fn build(self) -> Result<Server, String> {
        if self.workers == 0 {
            return Err("hace falta al menos un worker".to_string());
        }
        Ok(Server { host: self.host, port: self.port, workers: self.workers })
    }
}

fn main() {
    let server = Server::builder("localhost").port(3000).build().unwrap();
    println!("{}:{} con {} workers", server.host, server.port, server.workers);
    println!("{:?}", Server::builder("x").workers(0).build());
}
```

- Lo obligatorio va en `builder(...)`; lo opcional, en métodos con valores por defecto.
- Cada método toma `mut self` y lo devuelve, así que se encadenan.
- `build()` es el sitio para validar el conjunto y devolver un `Result`.

## Typestate: el estado en el tipo

A veces el problema no es un valor, sino un **orden**: no se puede enviar un mensaje por una conexión que aún no se ha abierto. Con *typestate*, cada estado es un tipo distinto, y los métodos de cada estado solo existen en ese tipo:

```rust
struct Closed;
struct Open {
    sent: Vec<String>,
}

struct Connection<State> {
    address: String,
    state: State,
}

impl Connection<Closed> {
    fn new(address: &str) -> Connection<Closed> {
        Connection { address: address.to_string(), state: Closed }
    }

    fn open(self) -> Connection<Open> {
        Connection { address: self.address, state: Open { sent: Vec::new() } }
    }
}

impl Connection<Open> {
    fn send(&mut self, message: &str) {
        self.state.sent.push(message.to_string());
    }

    fn close(self) -> Connection<Closed> {
        println!("{} mensajes enviados a {}", self.state.sent.len(), self.address);
        Connection { address: self.address, state: Closed }
    }
}

fn main() {
    let conn = Connection::new("torre:7000");
    // conn.send("hola"); // does not compile: `send` does not exist on Connection<Closed>
    let mut conn = conn.open();
    conn.send("hola");
    conn.send("adiós");
    let _closed = conn.close();
}
```

`open` y `close` **consumen** la conexión y devuelven otra de distinto tipo, así que no queda ninguna variable vieja con el estado equivocado. Llamar a `send` sobre una conexión cerrada no es un error en tiempo de ejecución: es un método que no existe.

El typestate es potente, pero complica las firmas. Úsalo cuando un error de orden sea grave y fácil de cometer; para lo demás, un enum de estados (lo verás en la lección 8) suele bastar.

## Misión

Una pregunta sobre newtypes, unos huecos en una puerta con typestate y un builder de peticiones HTTP.
