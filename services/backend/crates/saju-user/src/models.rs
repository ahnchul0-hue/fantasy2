use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use saju_common::types::UserId;

/// Social login provider enum
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "VARCHAR", rename_all = "lowercase")]
pub enum Provider {
    Kakao,
    Naver,
    Apple,
    Google,
}

impl Provider {
    pub fn as_str(&self) -> &'static str {
        match self {
            Provider::Kakao => "kakao",
            Provider::Naver => "naver",
            Provider::Apple => "apple",
            Provider::Google => "google",
        }
    }

    pub fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "kakao" => Ok(Provider::Kakao),
            "naver" => Ok(Provider::Naver),
            "apple" => Ok(Provider::Apple),
            "google" => Ok(Provider::Google),
            _ => Err(format!("Unknown provider: {}", s)),
        }
    }
}

/// User entity mapped to users table
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: UserId,
    pub provider: String,
    pub provider_id: String,
    pub email: Option<String>,
    pub nickname: Option<String>,
    pub birth_date: Option<NaiveDate>,
    pub birth_time: Option<NaiveTime>,
    pub birth_type: String,
    pub is_leap_month: bool,
    pub gender: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Input for creating a new user via social login
#[derive(Debug, Clone, Deserialize)]
pub struct CreateUserInput {
    pub provider: String,
    pub provider_id: String,
    pub email: Option<String>,
    pub nickname: Option<String>,
}

/// Input for updating user birth profile
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateProfileInput {
    pub birth_date: Option<NaiveDate>,
    pub birth_time: Option<NaiveTime>,
    pub birth_type: String,       // "solar" or "lunar"
    pub is_leap_month: bool,
    pub gender: Option<String>,
    pub nickname: Option<String>,
}

/// Response for find-or-create endpoint
#[derive(Debug, Serialize)]
pub struct FindOrCreateResult {
    pub user: User,
    pub is_new: bool,
}
