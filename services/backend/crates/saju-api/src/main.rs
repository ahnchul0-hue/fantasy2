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

    let state = AppState {
        user_repo,
        jwt_service,
        config: config.clone(),
    };

    let app = Router::new()
        .route("/health", get(health::health_check))
        .nest("/internal/users", routes::internal_users::router())
        .nest("/internal/auth", routes::internal_auth::router())
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    let addr = format!("{}:{}", config.host, config.port);

    tracing::info!("Starting saju-api server on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
