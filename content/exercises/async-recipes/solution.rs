use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Runs a future to the end (already written: you will build one yourself in lesson 3).
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

pub type Pantry<'a> = [(&'a str, u32)];

/// How much of `ingredient` there is.
pub async fn fetch(ingredient: &str, pantry: &Pantry<'_>) -> Option<u32> {
    pantry.iter().find(|(name, _)| *name == ingredient).map(|(_, amount)| *amount)
}

/// Whether the pantry has enough of everything in `recipe`.
pub async fn can_cook(recipe: &Pantry<'_>, pantry: &Pantry<'_>) -> bool {
    for (ingredient, needed) in recipe {
        match fetch(ingredient, pantry).await {
            Some(have) if have >= *needed => {}
            _ => return false,
        }
    }
    true
}

/// Names of the recipes that can be cooked, in order.
pub async fn cookable<'a>(recipes: &[(&'a str, Vec<(&str, u32)>)], pantry: &Pantry<'_>) -> Vec<&'a str> {
    let mut names = Vec::new();
    for (name, recipe) in recipes {
        if can_cook(recipe, pantry).await {
            names.push(*name);
        }
    }
    names
}
