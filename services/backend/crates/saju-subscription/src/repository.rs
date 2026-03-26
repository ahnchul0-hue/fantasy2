/// Subscription repository for database operations
pub struct SubscriptionRepository;

impl SubscriptionRepository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SubscriptionRepository {
    fn default() -> Self {
        Self::new()
    }
}
