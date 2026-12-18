use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct Station {
    pub name: String,
    parent: RefCell<Weak<Station>>,
    children: RefCell<Vec<Rc<Station>>>,
}

/// A new station with no parent and no children.
pub fn station(name: &str) -> Rc<Station> {
    Rc::new(Station {
        name: name.to_string(),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(Vec::new()),
    })
}

/// Makes `child` a tributary of `parent`.
pub fn connect(parent: &Rc<Station>, child: &Rc<Station>) {
    // Your code here
    todo!("connect {} to {}", child.name, parent.name)
}

impl Station {
    pub fn parent_name(&self) -> Option<String> {
        // Your code here
        todo!("parent of {} ({} glances)", self.name, self.parent.borrow().weak_count())
    }

    pub fn children_names(&self) -> Vec<String> {
        // Your code here
        todo!("{} children", self.children.borrow().len())
    }

    /// The names from this station up to the root.
    pub fn path_to_source(&self) -> Vec<String> {
        // Your code here
        todo!("climb from {}", self.name)
    }
}
