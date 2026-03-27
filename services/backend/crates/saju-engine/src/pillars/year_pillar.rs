//! 년주 (Year Pillar) calculation.
//!
//! The saju year changes at 입춘 (Ipchun / Start of Spring), NOT at January 1st.
//! Births before 입춘 belong to the previous saju year.
//!
//! Formula: `year_ganzhi_index = (saju_year - 4) % 60`
//!
//! The -4 offset accounts for the fact that the 60 GanZhi cycle's epoch
//! is 4 years before the common era (甲子 = year 4 BC in the traditional count,
//! which maps to index 0).

use chrono::NaiveDate;

use crate::calendar::solar_terms::get_ipchun;
use crate::calendar::types::{GanZhi, SajuError};

/// Calculate the year pillar (년주) for a given effective solar date.
///
/// The saju year changes at 입춘 (Start of Spring), NOT at Jan 1.
/// - Before 입춘 of the calendar year -> use previous year
/// - At or after 입춘 -> use current year
///
/// # Parameters
/// - `effective_date`: The solar date (already adjusted for 야자시 if needed)
/// - `effective_hour`: Hour (0-23) for minute-level 입춘 comparison
/// - `effective_minute`: Minute (0-59) for minute-level 입춘 comparison
///
/// # Errors
/// Returns `SajuError::DateOutOfRange` if the year is outside the supported range.
pub fn calculate_year_pillar(
    effective_date: NaiveDate,
    effective_hour: u8,
    effective_minute: u8,
) -> Result<GanZhi, SajuError> {
    let calendar_year = effective_date.year();

    // Get 입춘 for this calendar year
    let (ip_month, ip_day, ip_hour, ip_minute) = get_ipchun(calendar_year)?;

    // Compare (month, day, hour, minute) tuples lexicographically
    let effective_tuple = (
        effective_date.month() as u8,
        effective_date.day() as u8,
        effective_hour,
        effective_minute,
    );
    let ipchun_tuple = (ip_month, ip_day, ip_hour, ip_minute);

    let saju_year = if effective_tuple < ipchun_tuple {
        calendar_year - 1
    } else {
        calendar_year
    };

    // (saju_year - 4) % 60, handling negative modulo correctly
    let raw = (saju_year - 4) % 60;
    let ganzhi_index = if raw < 0 { (raw + 60) as usize } else { raw as usize };
    Ok(GanZhi::from_index(ganzhi_index))
}

use chrono::Datelike;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, HeavenlyStem};

    /// Helper to make assertions more readable
    fn year_pillar(y: i32, m: u32, d: u32, hour: u8, minute: u8) -> GanZhi {
        let date = NaiveDate::from_ymd_opt(y, m, d).unwrap();
        calculate_year_pillar(date, hour, minute).unwrap()
    }

    #[test]
    fn year_pillar_1984_after_ipchun() {
        // 1984-02-05 (after 입춘) -> saju year 1984
        // (1984 - 4) % 60 = 1980 % 60 = 0 -> 甲子
        let gz = year_pillar(1984, 2, 5, 0, 0);
        assert_eq!(gz.stem, HeavenlyStem::Gap);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
        assert_eq!(gz.index(), 0);
        assert_eq!(format!("{}", gz), "甲子");
    }

    #[test]
    fn year_pillar_2024_before_ipchun() {
        // 2024-01-01 is before 입춘 -> saju year 2023
        // (2023 - 4) % 60 = 2019 % 60 = 39 -> 癸卯
        let gz = year_pillar(2024, 1, 1, 0, 0);
        assert_eq!(gz.stem, HeavenlyStem::Gye);
        assert_eq!(gz.branch, EarthlyBranch::Myo);
        assert_eq!(gz.index(), 39);
        assert_eq!(format!("{}", gz), "癸卯");
    }

    #[test]
    fn year_pillar_2024_after_ipchun() {
        // 2024 입춘 is Feb 4 at some time. After that -> saju year 2024
        // (2024 - 4) % 60 = 2020 % 60 = 40 -> 甲辰
        let gz = year_pillar(2024, 2, 5, 0, 0);
        assert_eq!(gz.stem, HeavenlyStem::Gap);
        assert_eq!(gz.branch, EarthlyBranch::Jin);
        assert_eq!(gz.index(), 40);
        assert_eq!(format!("{}", gz), "甲辰");
    }

    #[test]
    fn year_pillar_1984_before_ipchun() {
        // 1984-02-03 (before 입춘 of 1984) -> saju year 1983
        // (1983 - 4) % 60 = 1979 % 60 = 59 -> 癸亥
        let gz = year_pillar(1984, 2, 3, 0, 0);
        assert_eq!(gz.stem, HeavenlyStem::Gye);
        assert_eq!(gz.branch, EarthlyBranch::Hae);
        assert_eq!(gz.index(), 59);
        assert_eq!(format!("{}", gz), "癸亥");
    }

    #[test]
    fn year_pillar_2000() {
        // 2000-03-01 (well after 입춘) -> saju year 2000
        // (2000 - 4) % 60 = 1996 % 60 = 16 -> 庚辰
        let gz = year_pillar(2000, 3, 1, 0, 0);
        assert_eq!(gz.stem, HeavenlyStem::Gyeong);
        assert_eq!(gz.branch, EarthlyBranch::Jin);
        assert_eq!(gz.index(), 16);
    }

    #[test]
    fn year_pillar_1940() {
        // 1940-06-01 (after 입춘) -> saju year 1940
        // (1940 - 4) % 60 = 1936 % 60 = 16 -> 庚辰
        let gz = year_pillar(1940, 6, 1, 0, 0);
        assert_eq!(gz.index(), 16);
    }

    #[test]
    fn year_pillar_2100() {
        // 2100-06-01 (after 입춘) -> saju year 2100
        // (2100 - 4) % 60 = 2096 % 60 = 56 -> 庚申
        let gz = year_pillar(2100, 6, 1, 0, 0);
        assert_eq!(gz.stem, HeavenlyStem::Gyeong);
        assert_eq!(gz.branch, EarthlyBranch::Sin);
        assert_eq!(gz.index(), 56);
    }

    #[test]
    fn year_pillar_minute_level_ipchun_comparison() {
        // Use a time just before and just after the known 입춘 time for 2024
        // 2024 입춘: check what the table says
        let (ip_month, ip_day, ip_hour, ip_minute) =
            get_ipchun(2024).unwrap();

        // Just before 입춘 -> previous year
        let before = calculate_year_pillar(
            NaiveDate::from_ymd_opt(2024, ip_month as u32, ip_day as u32).unwrap(),
            ip_hour,
            ip_minute.saturating_sub(1),
        )
        .unwrap();

        // At 입춘 -> current year
        let at = calculate_year_pillar(
            NaiveDate::from_ymd_opt(2024, ip_month as u32, ip_day as u32).unwrap(),
            ip_hour,
            ip_minute,
        )
        .unwrap();

        // They should differ (previous year vs current year)
        assert_ne!(before.index(), at.index());
        // before should be saju year 2023 (index 39), at should be 2024 (index 40)
        assert_eq!(before.index(), 39);
        assert_eq!(at.index(), 40);
    }

    #[test]
    fn year_pillar_out_of_range() {
        let result = calculate_year_pillar(
            NaiveDate::from_ymd_opt(1939, 6, 1).unwrap(),
            0,
            0,
        );
        assert!(result.is_err());
    }
}
