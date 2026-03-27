use axum::{routing::get, Router};
use saju_common::config::AppConfig;
use saju_user::{JwtService, UserRepository};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod health;
mod routes;

/// Shared application state passed to all handlers
#[derive(Clone)]
pub struct AppState {
    pub user_repo: UserRepository,
    pub jwt_service: Arc<JwtService>,
    pub config: AppConfig,
    pub claude_client: Arc<saju_engine::ai::ClaudeClient>,
    pub redis_client: Option<redis::aio::ConnectionManager>,
}

#[tokio::main]
async fn main() {
    // Load .env file if present
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "saju_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = AppConfig::from_env().expect("Failed to load AppConfig from environment");

    // Initialize database connection pool
    let pool = sqlx::PgPool::connect(&config.database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    tracing::info!("Connected to PostgreSQL");

    // Initialize services
    let user_repo = UserRepository::new(pool);
    let jwt_service = Arc::new(
        JwtService::new(&config.jwt_private_key, &config.jwt_public_key)
            .expect("Failed to initialize JwtService with RSA keys"),
    );

    // Initialize Claude AI client
    let claude_config = saju_engine::ai::ClaudeConfig {
        api_key: std::env::var("CLAUDE_API_KEY").unwrap_or_default(),
        model: std::env::var("CLAUDE_MODEL")
            .unwrap_or_else(|_| "claude-sonnet-4-20250514".into()),
        max_tokens: 4096,
        timeout_secs: 30,
        max_retries: 3,
        base_url: "https://api.anthropic.com".into(),
    };
    let claude_client = Arc::new(saju_engine::ai::ClaudeClient::new(claude_config));

    // Initialize Redis connection (DB 1 for backend, matching Phase 1 design)
    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/1".into());
    let redis_client = match redis::Client::open(redis_url.as_str()) {
        Ok(client) => match redis::aio::ConnectionManager::new(client).await {
            Ok(conn) => {
                tracing::info!("Connected to Redis");
                Some(conn)
            }
            Err(e) => {
                tracing::warn!("Failed to connect to Redis (continuing without cache): {e}");
                None
            }
        },
        Err(e) => {
            tracing::warn!("Invalid Redis URL (continuing without cache): {e}");
            None
        }
    };

    let state = AppState {
        user_repo,
        jwt_service,
        config: config.clone(),
        claude_client,
        redis_client,
    };

    let app = Router::new()
        .route("/health", get(health::health_check))
        .nest("/internal/users", routes::internal_users::router())
        .nest("/internal/auth", routes::internal_auth::router())
        .nest("/internal/saju", routes::internal_saju::router())
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    let addr = format!("{}:{}", config.host, config.port);

    tracing::info!("Starting saju-api server on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
