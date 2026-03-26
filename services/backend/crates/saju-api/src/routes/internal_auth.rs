use axum::{
    extract::State,
    http::HeaderMap,
    routing::post,
    Json, Router,
};
use saju_common::error::AppError;
use saju_common::types::UserId;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AppState;

/// Request body for POST /internal/auth/tokens
#[derive(Debug, Deserialize)]
pub struct TokenRequest {
    pub user_id: String,
    pub provider: String,
    pub tier: String,
    pub device_id: String,
}

/// Response body for POST /internal/auth/tokens
#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub jti: String,
}

/// Validate the X-Internal-Key header against the configured internal API key
fn validate_internal_key(headers: &HeaderMap, expected_key: &str) -> Result<(), AppError> {
    let key = headers
        .get("X-Internal-Key")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing X-Internal-Key header".to_string()))?;

    if key != expected_key {
        return Err(AppError::Unauthorized("Invalid internal API key".to_string()));
    }
    Ok(())
}

/// POST /internal/auth/tokens
/// Generates an access token + refresh token pair for the given user.
/// Called by the TS gateway after social login verification.
async fn generate_tokens(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<TokenRequest>,
) -> Result<Json<TokenResponse>, AppError> {
    validate_internal_key(&headers, &state.config.internal_api_key)?;

    // Parse user_id as UUID
    let user_uuid = Uuid::parse_str(&input.user_id)
        .map_err(|e| AppError::Validation(format!("Invalid user_id: {}", e)))?;

    let user_id = UserId(user_uuid);

    tracing::info!(
        user_id = %input.user_id,
        provider = %input.provider,
        tier = %input.tier,
        "Generating token pair"
    );

    // Generate access token
    let access_token = state
        .jwt_service
        .generate_access_token(user_id, &input.provider, &input.tier, &input.device_id)
        .map_err(|e| AppError::Internal(format!("Failed to generate access token: {}", e)))?;

    // Generate refresh token with unique jti
    let (refresh_token, jti) = state
        .jwt_service
        .generate_refresh_token(user_id, &input.device_id)
        .map_err(|e| AppError::Internal(format!("Failed to generate refresh token: {}", e)))?;

    Ok(Json(TokenResponse {
        access_token,
        refresh_token,
        jti,
    }))
}

/// Build the internal auth router
pub fn router() -> Router<AppState> {
    Router::new().route("/tokens", post(generate_tokens))
}
