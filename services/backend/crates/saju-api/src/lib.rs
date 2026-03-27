//! saju-api library exports for integration testing.
//!
//! This module re-exports the AppState and route modules so that
//! integration tests can construct test apps without running the full server.

pub mod health;
pub mod routes;

use saju_common::config::AppConfig;
use saju_user::{JwtService, UserRepository};
use std::sync::Arc;

/// Shared application state passed to all handlers
#[derive(Clone)]
pub struct AppState {
    pub user_repo: UserRepository,
    pub jwt_service: Arc<JwtService>,
    pub config: AppConfig,
    pub claude_client: Arc<saju_engine::ai::ClaudeClient>,
    pub redis_client: Option<redis::aio::ConnectionManager>,
}
