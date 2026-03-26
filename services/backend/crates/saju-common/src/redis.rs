use redis::aio::ConnectionManager;
use redis::Client;

/// Redis connection pool wrapper using connection-manager.
///
/// Default URL: `redis://localhost:6379/1` (DB 1 for backend).
/// Uses `ConnectionManager` for automatic reconnection handling.
#[derive(Clone)]
pub struct RedisPool {
    conn: ConnectionManager,
}

impl RedisPool {
    /// Create a new Redis pool from URL.
    ///
    /// Default URL: `redis://localhost:6379/1` (DB 1 for backend)
    pub async fn new(redis_url: &str) -> Result<Self, redis::RedisError> {
        let client = Client::open(redis_url)?;
        let conn = ConnectionManager::new(client).await?;
        tracing::info!("Redis connected (backend, DB 1)");
        Ok(Self { conn })
    }

    /// Get a reference to the connection manager.
    pub fn connection(&self) -> ConnectionManager {
        self.conn.clone()
    }

    /// Health check - send PING and expect PONG.
    pub async fn health_check(&self) -> bool {
        let mut conn = self.conn.clone();
        match redis::cmd("PING")
            .query_async::<String>(&mut conn)
            .await
        {
            Ok(response) => response == "PONG",
            Err(e) => {
                tracing::warn!("Redis health check failed: {}", e);
                false
            }
        }
    }
}
