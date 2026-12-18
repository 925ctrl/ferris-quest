#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[derive(Default)]
    struct MemoryRepo(HashSet<String>);

    impl UserRepo for MemoryRepo {
        fn exists(&self, email: &str) -> bool {
            self.0.contains(email)
        }

        fn save(&mut self, email: &str) {
            self.0.insert(email.to_string());
        }
    }

    #[derive(Default)]
    struct Outbox(Vec<(String, String)>);

    impl Mailer for Outbox {
        fn send(&mut self, to: &str, body: &str) {
            self.0.push((to.to_string(), body.to_string()));
        }
    }

    fn service() -> Signup<MemoryRepo, Outbox> {
        Signup::new(MemoryRepo::default(), Outbox::default())
    }

    #[test]
    fn registers_new_user() {
        let mut s = service();
        assert_eq!(s.register("ferris@rust.dev"), Ok(()));
        assert!(s.repo.0.contains("ferris@rust.dev"));
        assert_eq!(s.mailer.0, vec![("ferris@rust.dev".to_string(), "Welcome, ferris@rust.dev!".to_string())]);
    }

    #[test]
    fn normalizes_email() {
        let mut s = service();
        assert_eq!(s.register("  Ferris@Rust.DEV "), Ok(()));
        assert!(s.repo.0.contains("ferris@rust.dev"));
        assert_eq!(s.mailer.0[0].0, "ferris@rust.dev");
    }

    #[test]
    fn rejects_invalid() {
        let mut s = service();
        for bad in ["ferris", "@rust.dev", "a@b@c.dev", "a@dev", "a@.dev", "a@dev.", ""] {
            assert_eq!(s.register(bad), Err(SignupError::InvalidEmail), "{bad:?}");
        }
        assert!(s.repo.0.is_empty());
        assert!(s.mailer.0.is_empty());
    }

    #[test]
    fn rejects_duplicate() {
        let mut s = service();
        assert_eq!(s.register("corro@rust.dev"), Ok(()));
        assert_eq!(s.register("CORRO@rust.dev"), Err(SignupError::AlreadyRegistered));
        assert_eq!(s.mailer.0.len(), 1);
    }
}
