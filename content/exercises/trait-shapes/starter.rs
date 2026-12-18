pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

pub struct Rect {
    pub width: f64,
    pub height: f64,
}

pub struct Circle {
    pub radius: f64,
}

pub struct Square(pub f64);

// Your code here: impl Shape for Rect, Circle and Square.
// For the circle, add `use std::f64::consts::PI;` at the top.
