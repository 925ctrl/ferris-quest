#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    #[test]
    fn swaps_values() {
        let mut a = 1;
        let mut b = 2;
        // SAFETY: both pointers come from live locals.
        unsafe { swap_raw(&raw mut a, &raw mut b) };
        assert_eq!((a, b), (2, 1));
    }

    #[test]
    fn swap_same_pointer() {
        let mut a = 9;
        let p = &raw mut a;
        // SAFETY: `p` points to a live local; equal pointers are allowed.
        unsafe { swap_raw(p, p) };
        assert_eq!(a, 9);
    }

    #[test]
    fn sums_slice() {
        let numbers = [3, 1, 4, 1, 5];
        // SAFETY: `numbers` has 5 elements.
        assert_eq!(unsafe { sum_raw(numbers.as_ptr(), 5) }, 14);
        // SAFETY: 2 <= 5.
        assert_eq!(unsafe { sum_raw(numbers.as_ptr(), 2) }, 4);
    }

    #[test]
    fn sums_nothing() {
        let numbers = [8];
        // SAFETY: no element is read.
        assert_eq!(unsafe { sum_raw(numbers.as_ptr(), 0) }, 0);
    }

    #[test]
    fn reads_or_zero() {
        let seven = 7;
        // SAFETY: a pointer to a live local, then a null pointer.
        unsafe {
            assert_eq!(first_or_zero(&seven), 7);
            assert_eq!(first_or_zero(ptr::null()), 0);
        }
    }
}
