use axum::{
    extract::{Path, State},
    http::HeaderMap,
    routing::{get, post, put},
    Json, Router,
};
use saju_common::error::AppError;
use saju_common::types::UserId;
use saju_user::models::{CreateUserInput, FindOrCreateResult, UpdateProfileInput, User};
use uuid::Uuid;

use crate::AppState;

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

/// POST /internal/users/find-or-create
/// Finds existing user by provider+provider_id or creates a new one
async fn find_or_create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<CreateUserInput>,
) -> Result<Json<FindOrCreateResult>, AppError> {
    validate_internal_key(&headers, &state.config.internal_api_key)?;

    tracing::info!(
        provider = %input.provider,
        provider_id = %input.provider_id,
        "find-or-create user"
    );

    let result = state.user_repo.find_or_create(input).await?;
    Ok(Json(result))
}

/// GET /internal/users/:id
/// Retrieves a user by UUID
async fn get_user(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<User>, AppError> {
    validate_internal_key(&headers, &state.config.internal_api_key)?;

    let user = state
        .user_repo
        .find_by_id(UserId(id))
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", id)))?;
    Ok(Json(user))
}

/// PUT /internal/users/:id/profile
/// Updates a user's birth profile information
async fn update_profile(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateProfileInput>,
) -> Result<Json<User>, AppError> {
    validate_internal_key(&headers, &state.config.internal_api_key)?;

    tracing::info!(user_id = %id, "update user profile");

    let user = state.user_repo.update_profile(UserId(id), input).await?;
    Ok(Json(user))
}

/// Build the internal users router
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/find-or-create", post(find_or_create))
        .route("/{id}", get(get_user))
        .route("/{id}/profile", put(update_profile))
}
