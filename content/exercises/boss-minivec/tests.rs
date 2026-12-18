#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn pushes_and_gets() {
        let mut v = MiniVec::new();
        assert!(v.is_empty());
        v.push(10);
        v.push(20);
        v.push(30);
        assert_eq!(v.len(), 3);
        assert_eq!(v.get(1), Some(&20));
        assert_eq!(v.get(3), None);
    }

    #[test]
    fn grows_capacity() {
        let mut v = MiniVec::new();
        for i in 0..1000u64 {
            v.push(i * 3);
        }
        assert_eq!(v.len(), 1000);
        assert!(v.capacity() >= 1000);
        for i in 0..1000u64 {
            assert_eq!(v.get(i as usize), Some(&(i * 3)));
        }
    }

    #[test]
    fn pops_owned_values() {
        let mut v = MiniVec::new();
        v.push(String::from("sword"));
        v.push(String::from("shield"));
        assert_eq!(v.pop(), Some(String::from("shield")));
        assert_eq!(v.pop(), Some(String::from("sword")));
        assert_eq!(v.pop(), None);
        assert!(v.is_empty());
    }

    #[test]
    fn views_as_slice() {
        let mut v = MiniVec::new();
        assert_eq!(v.as_slice(), &[] as &[i32]);
        v.push(1);
        v.push(2);
        v.push(3);
        assert_eq!(v.as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn drop_releases_elements() {
        let gem = Rc::new("gem");
        let mut v = MiniVec::new();
        for _ in 0..10 {
            v.push(Rc::clone(&gem));
        }
        assert_eq!(Rc::strong_count(&gem), 11);
        drop(v);
        assert_eq!(Rc::strong_count(&gem), 1);
    }

    #[test]
    fn pop_then_drop_once() {
        let gem = Rc::new("gem");
        let mut v = MiniVec::new();
        v.push(Rc::clone(&gem));
        v.push(Rc::clone(&gem));
        let taken = v.pop().unwrap();
        drop(v);
        assert_eq!(Rc::strong_count(&gem), 2);
        drop(taken);
        assert_eq!(Rc::strong_count(&gem), 1);
    }
}
