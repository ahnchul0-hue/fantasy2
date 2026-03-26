//! Integration tests for UserRepository.
//!
//! Uses `#[sqlx::test]` with auto-applied migrations to test against a real PostgreSQL database.
//! Each test runs in its own transaction that is rolled back after the test.

use chrono::NaiveDate;
use chrono::NaiveTime;
use saju_common::types::UserId;
use saju_user::models::{CreateUserInput, UpdateProfileInput};
use saju_user::repository::UserRepository;
use sqlx::PgPool;

/// Test: create a new user with Kakao provider
#[sqlx::test(migrations = "../../migrations")]
async fn test_create_user(pool: PgPool) {
    let repo = UserRepository::new(pool);

    let input = CreateUserInput {
        provider: "kakao".to_string(),
        provider_id: "kakao_test_001".to_string(),
        email: Some("test@kakao.com".to_string()),
        nickname: Some("테스트유저".to_string()),
    };

    let user = repo.create(input).await.expect("should create user");

    assert_eq!(user.provider, "kakao");
    assert_eq!(user.provider_id, "kakao_test_001");
    assert_eq!(user.email.as_deref(), Some("test@kakao.com"));
    assert_eq!(user.nickname.as_deref(), Some("테스트유저"));
    assert_eq!(user.birth_type, "solar"); // default
    assert!(!user.is_leap_month); // default
    assert!(user.birth_date.is_none());
    assert!(user.birth_time.is_none());
    assert!(user.gender.is_none());
    // UUID id should be generated
    assert!(!user.id.0.is_nil());
}

/// Test: find user by provider + provider_id
#[sqlx::test(migrations = "../../migrations")]
async fn test_find_by_provider(pool: PgPool) {
    let repo = UserRepository::new(pool);

    // Create a user
    let input = CreateUserInput {
        provider: "kakao".to_string(),
        provider_id: "kakao_find_001".to_string(),
        email: None,
        nickname: None,
    };
    repo.create(input).await.expect("should create user");

    // Find by correct provider+id
    let found = repo
        .find_by_provider("kakao", "kakao_find_001")
        .await
        .expect("query should succeed");
    assert!(found.is_some(), "should find user by kakao+kakao_find_001");

    // Find by wrong provider (same provider_id)
    let not_found = repo
        .find_by_provider("naver", "kakao_find_001")
        .await
        .expect("query should succeed");
    assert!(
        not_found.is_none(),
        "should not find user with naver+kakao_find_001"
    );
}

/// Test: find_or_create returns is_new=true first time, is_new=false second time
#[sqlx::test(migrations = "../../migrations")]
async fn test_find_or_create(pool: PgPool) {
    let repo = UserRepository::new(pool);

    let input = CreateUserInput {
        provider: "naver".to_string(),
        provider_id: "naver_foc_001".to_string(),
        email: Some("foc@naver.com".to_string()),
        nickname: Some("FOC유저".to_string()),
    };

    // First call: should create (is_new=true)
    let result1 = repo
        .find_or_create(input.clone())
        .await
        .expect("should succeed");
    assert!(result1.is_new, "first call should return is_new=true");
    assert_eq!(result1.user.provider, "naver");

    // Second call with same provider+id: should find existing (is_new=false)
    let result2 = repo
        .find_or_create(input)
        .await
        .expect("should succeed");
    assert!(!result2.is_new, "second call should return is_new=false");
    assert_eq!(result2.user.id, result1.user.id);
}

/// Test: find user by UUID
#[sqlx::test(migrations = "../../migrations")]
async fn test_find_by_id(pool: PgPool) {
    let repo = UserRepository::new(pool);

    let input = CreateUserInput {
        provider: "apple".to_string(),
        provider_id: "apple_id_001".to_string(),
        email: None,
        nickname: None,
    };

    let created = repo.create(input).await.expect("should create user");

    // Find by returned UUID
    let found = repo
        .find_by_id(created.id)
        .await
        .expect("query should succeed");
    assert!(found.is_some(), "should find user by id");
    assert_eq!(found.unwrap().id, created.id);
}

/// Test: update user birth profile with all fields
#[sqlx::test(migrations = "../../migrations")]
async fn test_update_profile(pool: PgPool) {
    let repo = UserRepository::new(pool);

    // Create user first
    let input = CreateUserInput {
        provider: "google".to_string(),
        provider_id: "google_up_001".to_string(),
        email: Some("profile@google.com".to_string()),
        nickname: None,
    };
    let created = repo.create(input).await.expect("should create user");

    // Update profile with birth data
    let profile = UpdateProfileInput {
        birth_date: Some(NaiveDate::from_ymd_opt(1990, 5, 15).unwrap()),
        birth_time: Some(NaiveTime::from_hms_opt(14, 30, 0).unwrap()),
        birth_type: "lunar".to_string(),
        is_leap_month: true,
        gender: Some("male".to_string()),
        nickname: Some("프로필유저".to_string()),
    };

    let updated = repo
        .update_profile(created.id, profile)
        .await
        .expect("should update profile");

    assert_eq!(
        updated.birth_date,
        Some(NaiveDate::from_ymd_opt(1990, 5, 15).unwrap())
    );
    assert_eq!(
        updated.birth_time,
        Some(NaiveTime::from_hms_opt(14, 30, 0).unwrap())
    );
    assert_eq!(updated.birth_type, "lunar");
    assert!(updated.is_leap_month);
    assert_eq!(updated.gender.as_deref(), Some("male"));
    assert_eq!(updated.nickname.as_deref(), Some("프로필유저"));
}

/// Test: update profile with birth_time=None (시간 모름)
#[sqlx::test(migrations = "../../migrations")]
async fn test_update_profile_time_unknown(pool: PgPool) {
    let repo = UserRepository::new(pool);

    let input = CreateUserInput {
        provider: "kakao".to_string(),
        provider_id: "kakao_time_001".to_string(),
        email: None,
        nickname: None,
    };
    let created = repo.create(input).await.expect("should create user");

    // Update with birth_time=None
    let profile = UpdateProfileInput {
        birth_date: Some(NaiveDate::from_ymd_opt(1985, 12, 25).unwrap()),
        birth_time: None,
        birth_type: "solar".to_string(),
        is_leap_month: false,
        gender: Some("female".to_string()),
        nickname: None,
    };

    let updated = repo
        .update_profile(created.id, profile)
        .await
        .expect("should update profile");

    assert!(
        updated.birth_time.is_none(),
        "birth_time should be NULL when time unknown"
    );
    assert_eq!(
        updated.birth_date,
        Some(NaiveDate::from_ymd_opt(1985, 12, 25).unwrap())
    );
}

/// Test: delete user
#[sqlx::test(migrations = "../../migrations")]
async fn test_delete_user(pool: PgPool) {
    let repo = UserRepository::new(pool);

    let input = CreateUserInput {
        provider: "naver".to_string(),
        provider_id: "naver_del_001".to_string(),
        email: None,
        nickname: None,
    };
    let created = repo.create(input).await.expect("should create user");

    // Delete the user
    repo.delete(created.id)
        .await
        .expect("should delete user");

    // Verify user no longer exists
    let found = repo
        .find_by_id(created.id)
        .await
        .expect("query should succeed");
    assert!(found.is_none(), "user should not exist after deletion");
}

/// Test: unique constraint on provider + provider_id
#[sqlx::test(migrations = "../../migrations")]
async fn test_unique_constraint(pool: PgPool) {
    let repo = UserRepository::new(pool);

    let input = CreateUserInput {
        provider: "apple".to_string(),
        provider_id: "apple_dup_001".to_string(),
        email: Some("dup1@apple.com".to_string()),
        nickname: Some("First".to_string()),
    };

    // First creation succeeds
    repo.create(input.clone()).await.expect("first create should succeed");

    // Second creation with same provider+provider_id should fail
    let result = repo.create(input).await;
    assert!(
        result.is_err(),
        "duplicate provider+provider_id should fail with unique constraint"
    );
}
