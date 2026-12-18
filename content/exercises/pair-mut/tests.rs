#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_two_refs() {
        let mut values = [1, 2, 3];
        let (a, b) = pair_mut(&mut values, 0, 2).unwrap();
        *a += 10;
        *b += 20;
        assert_eq!(values, [11, 2, 23]);
    }

    #[test]
    fn keeps_argument_order() {
        let mut values = ['a', 'b', 'c'];
        let (first, second) = pair_mut(&mut values, 2, 0).unwrap();
        assert_eq!((*first, *second), ('c', 'a'));
    }

    #[test]
    fn same_index_is_none() {
        let mut values = [1, 2, 3];
        assert!(pair_mut(&mut values, 1, 1).is_none());
    }

    #[test]
    fn out_of_bounds_is_none() {
        let mut values = [1, 2, 3];
        assert!(pair_mut(&mut values, 0, 3).is_none());
        assert!(pair_mut(&mut values, 9, 1).is_none());
        let mut empty: [u8; 0] = [];
        assert!(pair_mut(&mut empty, 0, 1).is_none());
    }

    #[test]
    fn swaps_ends() {
        let mut values = [1, 2, 3, 4];
        swap_ends(&mut values);
        assert_eq!(values, [4, 2, 3, 1]);
        let mut one = [7];
        swap_ends(&mut one);
        assert_eq!(one, [7]);
        let mut none: [u8; 0] = [];
        swap_ends(&mut none);
    }
}
