//! Internal saju reading endpoints
//!
//! Provides:
//! - GET /manseryeok - 만세력 조회 (computation only, no AI)
//! - GET /reading/stream - SSE streaming saju reading
//! - POST /reading - Non-streaming saju reading fallback

use axum::Router;

use crate::AppState;

/// Build the internal saju router (stub, endpoints added in subsequent tasks)
pub fn router() -> Router<AppState> {
    Router::new()
}
