/// User repository trait for database operations
pub struct UserRepository;

impl UserRepository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for UserRepository {
    fn default() -> Self {
        Self::new()
    }
}
