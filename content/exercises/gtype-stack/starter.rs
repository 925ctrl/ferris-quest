pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { items: Vec::new() }
    }

    /// Adds `item` on top.
    pub fn push(&mut self, item: T) {
        // Your code here
        let _ = item;
        todo!()
    }

    /// Removes and gives the top item.
    pub fn pop(&mut self) -> Option<T> {
        // Your code here
        todo!()
    }

    /// The top item, without removing it.
    pub fn peek(&self) -> Option<&T> {
        // Your code here
        todo!()
    }

    pub fn len(&self) -> usize {
        // Your code here
        todo!("{} items", self.items.len())
    }

    pub fn is_empty(&self) -> bool {
        // Your code here
        todo!()
    }
}
