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
    // Your code here
    todo!("look for {ingredient} in {pantry:?}")
}

/// Whether the pantry has enough of everything in `recipe`.
pub async fn can_cook(recipe: &Pantry<'_>, pantry: &Pantry<'_>) -> bool {
    // Your code here
    todo!("can we cook {recipe:?} with {pantry:?}?")
}

/// Names of the recipes that can be cooked, in order.
pub async fn cookable<'a>(recipes: &[(&'a str, Vec<(&str, u32)>)], pantry: &Pantry<'_>) -> Vec<&'a str> {
    // Your code here
    todo!("which of {recipes:?} work with {pantry:?}?")
}
