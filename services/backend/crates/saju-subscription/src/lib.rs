//! Subscription and quota management service
//! - Tier management (free, per_reading, standard, premium)
//! - Subscription lifecycle (create, renew, cancel, expire)
//! - Usage quota tracking

pub mod repository;

pub use repository::SubscriptionRepository;
