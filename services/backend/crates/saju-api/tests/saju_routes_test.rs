//! Integration tests for saju API routes.
//!
//! Tests the GET /internal/saju/manseryeok endpoint with valid and invalid inputs.
//! Uses axum's oneshot to test handlers directly without a running server.
//!
//! Note: These tests focus on the manseryeok (computation-only) endpoint
//! since reading endpoints require a Claude API client.

use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

// ---------------------------------------------------------------------------
// Test RSA keys (generated for testing only, not used in production)
// ---------------------------------------------------------------------------

const TEST_PRIVATE_KEY: &str = "-----BEGIN PRIVATE KEY-----
MIIEvgIBADANBgkqhkiG9w0BAQEFAASCBKgwggSkAgEAAoIBAQDCMA/ryVYgvDRL
pgo2NaO29rnABVPkPMaXuLty/Zzut+V92v61tlzIT6Ca9ugcrs26SeHnl7PwU/uL
FJ9DRI2bG1uMvKAdwwuG3ILnwLhP0D2HhhcnkUuWJQRAR/X3NmeHlNgpeMhqY2w1
cg5jKXMQNa0N0BKXlIef4n7uW2aRwIh6scQrI57ib9JS9wNEfrYaiOtz4Ti3mt7R
t6dq4F02x09U/8iEAXA1TfNLVTAokeiCLlnxfepgtt9AEQf1iFbHRhQEm28R1eWH
M6bzv8hJYrSlYuzwTaHckNK7QYIMWvKiIX6A3MUucFqbKO79OVOSeBr+cAjGY8wO
jNAm5YpJAgMBAAECggEAJfIrYkltJadxVqkDDNXNgJbU9GN2Ib8IlaRZKN7LOFDC
LSZKqKqSlegNe8qsz9IOzIzccpuP43Id0O8+MfBm9XzSln1Tko1HJtrXT782pQ4N
v/phcu9vBE+GdaM6Os0sTO+2j+AU1clI32bCzfjPDcdXYkAbKfixyfoCEMTWlbtg
x8HZ4gwZQpmRlTCvkKz8QI/UB5QKWvmznk+UmbXVYAclUQ2XM0GiBXzYFEEoP6rD
3LnrV7KF6egu/xN/1zjUFyQwsr7HYak46fp2zvSuG2sRcD8FL09C21Sz+uHHSRpV
ZpdoFEruBAM6ANmbRMoUt8eMyfbBLTAmy63IkfRhAwKBgQD1L41Gghx7bFY/kNVT
kEJHsXlQm3luLGNU1WgUM2LPvE1/fRvsiMkTXy41W98t1XJzCxGYf2VOX1u0fTbf
F3unp4p+QA3GSDy59x0/PUJCpOIC2JfOJKz3N//6CmeiYbu6x/SZQlkJ81Du+Ds4
76megVHFOd3kQhfmThcH2x6zbwKBgQDKwK4jXj8Is3Ex88p+2gQPtSF2xoh51aDG
EJi4Pf0L07hX3snWYyF3/X8m8zluBgWSR+QDWZI+0vKfPy3b2iDOv52u9M8u+wVp
6Dw1z07VoUflb/3LwtArS7CS+Xqg82Hy/6uRV8L2jU5gVKVnzgbREMjZ4/bMeP7j
C+uRTyVhxwKBgHtuyf+iBva3rp/nqQ2dhVCUbw9+hd5KKGOP4AqzZ95O3PD+qe0l
W50OALRKIQvw9eImw1/zWqve48r0cohTSSQ4+0bdtlGJElFIr4ejrlTgrwthwOK9
ofn/TjWxwUSFUT4R5fi15x9UR/1WKHJcbRbn4aOZozSDdYay73M8A7OvAoGBALIx
EVqoNAHzoyJhvrAp77PWXyjCZ6OcKwaoA3C5mjHQy4z+kqlGyl1of12+GdUmmbLs
V+rRyARK5U0r+6PjWz4Zjf37zjLeDu37Wx93qTN74XI2MPnpp4bFqNQjSrE19fnY
1fKRDRofKqji+9P1cGxBsiQ9g+RE2s605T36L0J1AoGBAOFZvQpuVXg3wDHDlHfo
CmTZLHa4KEuPoQs/qUyGTQj9dAUyuXSWza4V3xjGUb335aDnBfcZABWCkfTSp7Mp
mPT04BhK9nyxRo4eVUz7AoUR4z6Oyo7sbIamj2UWffLx3WGpum4BP8HF6mrUPrKr
tFA6D6tIbRW68kQ/yFCWswDt
-----END PRIVATE KEY-----";

const TEST_PUBLIC_KEY: &str = "-----BEGIN PUBLIC KEY-----
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAwjAP68lWILw0S6YKNjWj
tva5wAVT5DzGl7i7cv2c7rflfdr+tbZcyE+gmvboHK7Nuknh55ez8FP7ixSfQ0SN
mxtbjLygHcMLhtyC58C4T9A9h4YXJ5FLliUEQEf19zZnh5TYKXjIamNsNXIOYylz
EDWtDdASl5SHn+J+7ltmkcCIerHEKyOe4m/SUvcDRH62Gojrc+E4t5re0benauBd
NsdPVP/IhAFwNU3zS1UwKJHogi5Z8X3qYLbfQBEH9YhWx0YUBJtvEdXlhzOm87/I
SWK0pWLs8E2h3JDSu0GCDFryoiF+gNzFLnBamyju/TlTknga/nAIxmPMDozQJuWK
SQIDAQAB
-----END PUBLIC KEY-----";

// ---------------------------------------------------------------------------
// Test app builder
// ---------------------------------------------------------------------------

/// Build a test Router with only the saju routes mounted.
///
/// Uses a minimal AppState that works for computation-only endpoints
/// (manseryeok) without requiring a real database or Claude API.
fn build_test_app() -> Router {
    use saju_api::AppState;
    use saju_common::config::AppConfig;
    use saju_engine::ai::{ClaudeClient, ClaudeConfig};
    use saju_user::{JwtService, UserRepository};
    use std::sync::Arc;

    // Create a lazy PgPool that doesn't actually connect
    // (manseryeok endpoint doesn't use the database)
    let pool = sqlx::PgPool::connect_lazy("postgres://test:test@localhost:5432/test_db")
        .expect("Failed to create lazy pool");
    let user_repo = UserRepository::new(pool);

    // JWT service with test RSA keys (not used by saju routes but required for AppState)
    let jwt_service = Arc::new(
        JwtService::new(TEST_PRIVATE_KEY, TEST_PUBLIC_KEY)
            .expect("Failed to create JwtService with test keys"),
    );

    let claude_config = ClaudeConfig {
        api_key: "test-api-key".to_string(),
        model: "claude-sonnet-4-test".to_string(),
        max_tokens: 1024,
        timeout_secs: 5,
        max_retries: 0,
        base_url: "http://localhost:0".to_string(),
    };
    let claude_client = Arc::new(ClaudeClient::new(claude_config));

    let config = AppConfig {
        database_url: "postgres://test:test@localhost:5432/test_db".to_string(),
        redis_url: "redis://localhost:6379/1".to_string(),
        host: "0.0.0.0".to_string(),
        port: 8080,
        jwt_private_key: TEST_PRIVATE_KEY.to_string(),
        jwt_public_key: TEST_PUBLIC_KEY.to_string(),
        internal_api_key: "test-internal-key".to_string(),
    };

    let state = AppState {
        user_repo,
        jwt_service,
        config,
        claude_client,
        redis_client: None,
    };

    Router::new()
        .nest("/internal/saju", saju_api::routes::internal_saju::router())
        .with_state(state)
}

/// Helper to extract body as JSON Value
async fn body_to_json(body: Body) -> Value {
    let bytes = body.collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

// ===========================================================================
// GET /internal/saju/manseryeok -- happy path
// ===========================================================================

#[tokio::test]
async fn test_manseryeok_valid_solar_date() {
    let app = build_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/internal/saju/manseryeok?birth_date=1990-03-15&birth_time=14:30&calendar_type=solar")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = body_to_json(response.into_body()).await;
    // Verify pillars structure
    assert!(body["pillars"]["year"]["stem_hanja"].is_string());
    assert!(body["pillars"]["month"]["stem_korean"].is_string());
    assert!(body["pillars"]["day"]["stem_element"].is_string());
    // Day pillar has no ten_god (always BiGyeon / self)
    assert!(body["pillars"]["day"]["ten_god"].is_null());
    // Analysis fields
    assert!(body["analysis"]["element_balance"]["wood"].is_number());
    assert!(body["analysis"]["element_balance"]["total"].is_number());
    assert!(body["analysis"]["day_master_strength"]["is_strong"].is_boolean());
    // Lunar date
    assert!(body["lunar_date"]["year"].is_number());
    assert!(body["solar_date"].is_string());
}

#[tokio::test]
async fn test_manseryeok_without_time() {
    let app = build_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/internal/saju/manseryeok?birth_date=1985-07-20&calendar_type=solar")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = body_to_json(response.into_body()).await;
    // Without birth time, hour pillar should be null
    assert!(body["pillars"]["hour"].is_null());
    assert!(body["birth_time"].is_null());
}

// ===========================================================================
// GET /internal/saju/manseryeok -- error cases
// ===========================================================================

#[tokio::test]
async fn test_manseryeok_missing_birth_date() {
    let app = build_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/internal/saju/manseryeok?calendar_type=solar")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_manseryeok_invalid_date_format() {
    let app = build_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/internal/saju/manseryeok?birth_date=not-a-date&calendar_type=solar")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body = body_to_json(response.into_body()).await;
    assert!(body["message"].as_str().unwrap().contains("birth_date"));
}

#[tokio::test]
async fn test_manseryeok_date_out_of_range() {
    let app = build_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/internal/saju/manseryeok?birth_date=1800-01-01&calendar_type=solar")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // 1800 is outside the supported range (1940-2100)
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_manseryeok_invalid_calendar_type() {
    let app = build_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/internal/saju/manseryeok?birth_date=1990-03-15&calendar_type=invalid")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let body = body_to_json(response.into_body()).await;
    assert!(body["message"].as_str().unwrap().contains("calendar_type"));
}

// ===========================================================================
// Response structure verification
// ===========================================================================

#[tokio::test]
async fn test_manseryeok_hidden_stems_present() {
    let app = build_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/internal/saju/manseryeok?birth_date=1990-03-15&birth_time=14:30&calendar_type=solar")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = body_to_json(response.into_body()).await;
    let year_hidden = &body["pillars"]["year"]["hidden_stems"];
    assert!(year_hidden.is_array());
    assert!(!year_hidden.as_array().unwrap().is_empty());

    let first_hidden = &year_hidden[0];
    assert!(first_hidden["hanja"].is_string());
    assert!(first_hidden["korean"].is_string());
    assert!(first_hidden["element"].is_string());
}

#[tokio::test]
async fn test_manseryeok_element_balance_sums_correctly() {
    let app = build_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/internal/saju/manseryeok?birth_date=1990-03-15&birth_time=14:30&calendar_type=solar")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let body = body_to_json(response.into_body()).await;
    let balance = &body["analysis"]["element_balance"];

    let wood = balance["wood"].as_u64().unwrap();
    let fire = balance["fire"].as_u64().unwrap();
    let earth = balance["earth"].as_u64().unwrap();
    let metal = balance["metal"].as_u64().unwrap();
    let water = balance["water"].as_u64().unwrap();
    let total = balance["total"].as_u64().unwrap();

    assert_eq!(
        wood + fire + earth + metal + water,
        total,
        "Element counts must sum to total"
    );
    assert_eq!(total, 8, "With 4 stems + 4 branches, total should be 8");
}
