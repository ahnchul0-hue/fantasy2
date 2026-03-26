use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed user ID wrapper
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct UserId(pub Uuid);

impl UserId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for UserId {
    fn default() -> Self {
        Self::new()
    }
}

/// Birth date type for 사주 calculations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CalendarType {
    Solar,
    Lunar { is_leap_month: bool },
}

/// Birth datetime input for 사주 calculation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BirthDateTime {
    pub date: NaiveDate,
    pub time: Option<NaiveTime>,
    pub calendar_type: CalendarType,
}
