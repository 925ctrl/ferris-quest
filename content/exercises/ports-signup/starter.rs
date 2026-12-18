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

impl<R: UserRepo, M: Mailer> Signup<R, M> {
    pub fn new(repo: R, mailer: M) -> Signup<R, M> {
        Signup { repo, mailer }
    }

    pub fn register(&mut self, email: &str) -> Result<(), SignupError> {
        // Your code here
        todo!("register {email:?}")
    }
}
