#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::thread;

    #[test]
    fn one_as_bits() {
        assert_eq!(float_to_bits(1.0), 0x3F80_0000);
    }

    #[test]
    fn matches_std() {
        for x in [0.0, -2.5, 3.14, f32::MAX, f32::INFINITY] {
            assert_eq!(float_to_bits(x), x.to_bits());
        }
    }

    #[test]
    fn round_trip() {
        for x in [0.5, -7.25, 1e-10, 12345.678] {
            assert_eq!(bits_to_float(float_to_bits(x)), x);
        }
        assert_eq!(bits_to_float(0x4049_0000), 3.140625);
    }

    #[test]
    fn tickets_never_repeat() {
        let handles: Vec<_> = (0..4)
            .map(|_| thread::spawn(|| (0..100).map(|_| next_ticket()).collect::<Vec<u32>>()))
            .collect();
        let mut seen = HashSet::new();
        for handle in handles {
            for ticket in handle.join().unwrap() {
                assert!(ticket > 0);
                assert!(seen.insert(ticket), "ticket {ticket} was given twice");
            }
        }
        assert_eq!(seen.len(), 400);
    }
}
