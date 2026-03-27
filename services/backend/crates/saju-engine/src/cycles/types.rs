//! Types for fortune cycle (운세 주기) calculations.
//!
//! Defines 대운 (major luck / 10-year cycles), 세운 (annual luck),
//! 월운 (monthly luck), 일운 (daily luck), and their aggregated result.

use serde::{Deserialize, Serialize};

use crate::calendar::types::GanZhi;

/// Gender -- required for 대운 direction calculation.
/// 양년남/음년여 = 순행(forward), 음년남/양년여 = 역행(reverse)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
}

/// 대운 direction: forward (순행) or reverse (역행) through the 60-cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleDirection {
    /// 순행 -- advance through 60-cycle (index + 1, + 2, ...)
    Forward,
    /// 역행 -- reverse through 60-cycle (index - 1, - 2, ...)
    Reverse,
}

// Serialize support for CycleDirection
impl Serialize for CycleDirection {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            CycleDirection::Forward => serializer.serialize_str("forward"),
            CycleDirection::Reverse => serializer.serialize_str("reverse"),
        }
    }
}

impl<'de> Deserialize<'de> for CycleDirection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        match s.as_str() {
            "forward" => Ok(CycleDirection::Forward),
            "reverse" => Ok(CycleDirection::Reverse),
            _ => Err(serde::de::Error::custom("expected 'forward' or 'reverse'")),
        }
    }
}

/// One 대운 (major luck) period -- a 10-year block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MajorCycle {
    /// The GanZhi for this 대운 period
    pub ganzhi: GanZhi,
    /// Age when this 대운 starts (inclusive)
    pub start_age: u8,
    /// Age when this 대운 ends (inclusive, start_age + 9)
    pub end_age: u8,
    /// Ordinal position (1-based: 1st 대운, 2nd 대운, ...)
    pub sequence: u8,
}

/// 세운 (annual luck) -- the year's GanZhi for a specific calendar year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnualCycle {
    pub ganzhi: GanZhi,
    pub year: i32,
}

/// 월운 (monthly luck) -- the month's GanZhi for a specific month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonthlyCycle {
    pub ganzhi: GanZhi,
    pub year: i32,
    /// Saju month (1=寅月 through 12=丑月)
    pub saju_month: u8,
}

/// 일운 (daily luck) -- the day's GanZhi for a specific date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyCycle {
    pub ganzhi: GanZhi,
    pub date: chrono::NaiveDate,
}

/// Complete cycle calculation result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CycleResult {
    /// 대운 periods (typically 8-10 entries, covering ages 0 to 80+)
    pub major_cycles: Vec<MajorCycle>,
    /// 대운 direction (순행 or 역행)
    pub direction: CycleDirection,
    /// 대운 start age (fractional years, rounded to nearest integer)
    pub major_cycle_start_age: u8,
    /// 세운 for the reference year
    pub annual_cycle: AnnualCycle,
    /// 월운 for the reference month
    pub monthly_cycle: MonthlyCycle,
    /// 일운 for the reference date
    pub daily_cycle: DailyCycle,
}
