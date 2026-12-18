#[derive(Debug)]
pub enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
}

pub fn num(n: i64) -> Expr {
    Expr::Num(n)
}

pub fn add(a: Expr, b: Expr) -> Expr {
    Expr::Add(Box::new(a), Box::new(b))
}

pub fn mul(a: Expr, b: Expr) -> Expr {
    Expr::Mul(Box::new(a), Box::new(b))
}

pub fn neg(e: Expr) -> Expr {
    Expr::Neg(Box::new(e))
}

/// The value of the expression.
pub fn eval(e: &Expr) -> i64 {
    // Your code here
    todo!("evaluate {e:?}")
}

/// The expression written out, with parentheses around each operation.
pub fn show(e: &Expr) -> String {
    // Your code here
    todo!("write {e:?}")
}

/// The height of the tree.
pub fn depth(e: &Expr) -> usize {
    // Your code here
    todo!("measure {e:?}")
}
