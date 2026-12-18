#[cfg(test)]
mod tests {
    use super::*;

    fn north() -> Password {
        Password { name: String::from("north"), word: String::from("moon") }
    }

    fn guests() -> GuestList {
        GuestList { name: String::from("guests"), names: vec![String::from("Ana"), String::from("Leo")] }
    }

    #[test]
    fn gates_open() {
        assert!(block_on(north().open("moon")));
        assert!(!block_on(north().open("sun")));
        assert!(block_on(guests().open("Leo")));
        assert!(!block_on(guests().open("Eva")));
    }

    #[test]
    fn pass_both_gates() {
        let only_moon = GuestList { name: String::from("guests"), names: vec![String::from("moon")] };
        assert_eq!(block_on(pass(&north(), &only_moon, "moon")), Ok(()));
    }

    #[test]
    fn pass_reports_gate() {
        assert_eq!(block_on(pass(&north(), &guests(), "Ana")), Err(String::from("stopped at north")));
        assert_eq!(block_on(pass(&guests(), &north(), "Leo")), Err(String::from("stopped at north")));
        assert_eq!(block_on(pass(&guests(), &guests(), "Eva")), Err(String::from("stopped at guests")));
    }

    #[test]
    fn retries_until_ok() {
        let mut calls = 0;
        let result = block_on(retry(5, async |n| {
            calls += 1;
            if n < 3 { Err(format!("try {n} failed")) } else { Ok(n * 10) }
        }));
        assert_eq!(result, Ok(30));
        assert_eq!(calls, 3);
    }

    #[test]
    fn retry_gives_up() {
        assert_eq!(block_on(retry(2, async |n| Err(format!("try {n} failed")))), Err(String::from("try 2 failed")));
        assert_eq!(block_on(retry(0, async |n| Ok(n))), Err(String::from("no attempts")));
    }
}
