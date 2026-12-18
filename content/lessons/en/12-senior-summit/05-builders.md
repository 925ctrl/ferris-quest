---
title: "Newtypes, builders and typestate"
summary: "Let the compiler watch for you: wrapper types so values never get mixed up, builders for configuration and states in the type."
zone: 12
order: 5
xp: 80
exercises: [newtype-quiz, typestate-fill, builder-request]
---

The best API is the one that **cannot be misused**. If a usage mistake can be turned into a compile error, users of your code discover it while writing it, not in production. Three patterns do almost all the work: *newtypes*, *builders* and *typestate*.

## Newtypes: no mixing apples and oranges

What does `fn transfer(from: u32, to: u32, amount: u32)` do? Nothing stops you from calling it with the arguments swapped, and it will compile. A **newtype** is a one-field struct that gives each meaning its own type:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct AccountId(u32);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Coins(u32);

fn transfer(from: AccountId, to: AccountId, amount: Coins) -> String {
    format!("{} coins from {} to {}", amount.0, from.0, to.0)
}

fn main() {
    let alice = AccountId(1);
    let bob = AccountId(2);
    println!("{}", transfer(alice, bob, Coins(50)));
    // transfer(alice, Coins(50), bob) would not compile
}
```

In memory, `AccountId` takes exactly the same space as a `u32`: the newtype costs nothing at runtime. And it lets you implement traits your way (a `Display` with units, for example) or restrict operations: if `Coins` does not implement `Mul`, nobody can multiply coins by coins by accident.

## Newtypes that validate

A newtype with a **private** field and a constructor that checks guarantees that every value of the type is valid. It is the *parse, don't validate* motto: you check once, at the border, and from then on the type says it all:

```rust
mod user {
    #[derive(Debug)]
    pub struct Username(String);

    impl Username {
        pub fn parse(text: &str) -> Result<Username, String> {
            let ok = (3..=16).contains(&text.len()) && text.chars().all(|c| c.is_ascii_alphanumeric());
            if ok { Ok(Username(text.to_string())) } else { Err(format!("invalid name: {text:?}")) }
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

use user::Username;

fn greet(name: &Username) -> String {
    format!("hello, {}", name.as_str()) // no need to check again
}

fn main() {
    let ferris = Username::parse("ferris").unwrap();
    println!("{}", greet(&ferris));
    println!("{:?}", Username::parse("not valid!"));
}
```

Since the field is private, outside the `user` module the only way to create a `Username` is `parse`. `greet` does not need to check anything again.

## Builders: many options, one readable call

A constructor with seven arguments is unreadable, and half of them are usually optional. The **builder** pattern separates configuration from construction: a helper type gathers the options with chainable methods and `build()` creates the final value:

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
            return Err("at least one worker is needed".to_string());
        }
        Ok(Server { host: self.host, port: self.port, workers: self.workers })
    }
}

fn main() {
    let server = Server::builder("localhost").port(3000).build().unwrap();
    println!("{}:{} with {} workers", server.host, server.port, server.workers);
    println!("{:?}", Server::builder("x").workers(0).build());
}
```

- What is mandatory goes in `builder(...)`; what is optional, in methods with default values.
- Each method takes `mut self` and returns it, so they chain.
- `build()` is the place to validate the whole set and return a `Result`.

## Typestate: the state in the type

Sometimes the problem is not a value, but an **order**: you cannot send a message over a connection that has not been opened yet. With *typestate*, each state is a different type, and each state's methods only exist on that type:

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
        println!("{} messages sent to {}", self.state.sent.len(), self.address);
        Connection { address: self.address, state: Closed }
    }
}

fn main() {
    let conn = Connection::new("tower:7000");
    // conn.send("hello"); // does not compile: `send` does not exist on Connection<Closed>
    let mut conn = conn.open();
    conn.send("hello");
    conn.send("bye");
    let _closed = conn.close();
}
```

`open` and `close` **consume** the connection and return another one of a different type, so no old variable is left with the wrong state. Calling `send` on a closed connection is not a runtime error: it is a method that does not exist.

Typestate is powerful, but it complicates signatures. Use it when an ordering mistake is serious and easy to make; for everything else, an enum of states (you will see it in lesson 8) is usually enough.

## Mission

A question about newtypes, a few gaps in a typestate door and a builder for HTTP requests.
