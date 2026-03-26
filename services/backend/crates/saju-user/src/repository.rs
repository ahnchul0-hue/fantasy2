use sqlx::PgPool;
use saju_common::error::AppError;
use saju_common::types::UserId;
use crate::models::{CreateUserInput, FindOrCreateResult, UpdateProfileInput, User};

#[derive(Clone)]
pub struct UserRepository {
    pool: PgPool,
}

impl UserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Find user by social provider + provider-specific ID
    pub async fn find_by_provider(
        &self,
        provider: &str,
        provider_id: &str,
    ) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE provider = $1 AND provider_id = $2"
        )
        .bind(provider)
        .bind(provider_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(user)
    }

    /// Create a new user (social login first time)
    pub async fn create(&self, input: CreateUserInput) -> Result<User, AppError> {
        let user = sqlx::query_as::<_, User>(
            r#"INSERT INTO users (provider, provider_id, email, nickname)
               VALUES ($1, $2, $3, $4)
               RETURNING *"#
        )
        .bind(&input.provider)
        .bind(&input.provider_id)
        .bind(&input.email)
        .bind(&input.nickname)
        .fetch_one(&self.pool)
        .await?;
        Ok(user)
    }

    /// Find or create user -- atomic operation for social login
    pub async fn find_or_create(
        &self,
        input: CreateUserInput,
    ) -> Result<FindOrCreateResult, AppError> {
        if let Some(user) = self.find_by_provider(&input.provider, &input.provider_id).await? {
            return Ok(FindOrCreateResult { user, is_new: false });
        }
        let user = self.create(input).await?;
        Ok(FindOrCreateResult { user, is_new: true })
    }

    /// Find user by UUID
    pub async fn find_by_id(&self, id: UserId) -> Result<Option<User>, AppError> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = $1"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(user)
    }

    /// Update user birth profile
    pub async fn update_profile(
        &self,
        id: UserId,
        input: UpdateProfileInput,
    ) -> Result<User, AppError> {
        let user = sqlx::query_as::<_, User>(
            r#"UPDATE users
               SET birth_date = $2, birth_time = $3, birth_type = $4,
                   is_leap_month = $5, gender = $6, nickname = COALESCE($7, nickname)
               WHERE id = $1
               RETURNING *"#
        )
        .bind(id)
        .bind(input.birth_date)
        .bind(input.birth_time)
        .bind(&input.birth_type)
        .bind(input.is_leap_month)
        .bind(&input.gender)
        .bind(&input.nickname)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("User {} not found", id.0)))?;
        Ok(user)
    }

    /// Delete user (PIPA compliance)
    pub async fn delete(&self, id: UserId) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("User {} not found", id.0)));
        }
        Ok(())
    }
}
