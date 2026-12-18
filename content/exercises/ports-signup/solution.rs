/// Port: where users are stored.
pub trait UserRepo {
    fn exists(&self, email: &str) -> bool;
    fn save(&mut self, email: &str);
}

/// Port: how messages are sent.
pub trait Mailer {
    fn send(&mut self, to: &str, body: &str);
}

#[derive(Debug, PartialEq)]
pub enum SignupError {
    InvalidEmail,
    AlreadyRegistered,
}

pub struct Signup<R, M> {
    pub repo: R,
    pub mailer: M,
}

fn is_valid(email: &str) -> bool {
    let Some((user, domain)) = email.split_once('@') else {
        return false;
    };
    !user.is_empty() && !domain.contains('@') && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
}

impl<R: UserRepo, M: Mailer> Signup<R, M> {
    pub fn new(repo: R, mailer: M) -> Signup<R, M> {
        Signup { repo, mailer }
    }

    pub fn register(&mut self, email: &str) -> Result<(), SignupError> {
        let email = email.trim().to_lowercase();
        if !is_valid(&email) {
            return Err(SignupError::InvalidEmail);
        }
        if self.repo.exists(&email) {
            return Err(SignupError::AlreadyRegistered);
        }
        self.repo.save(&email);
        self.mailer.send(&email, &format!("Welcome, {email}!"));
        Ok(())
    }
}
