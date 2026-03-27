//! Main entry point for 사주팔자 (Four Pillars) calculation.
//!
//! The `calculate_four_pillars()` function orchestrates all pillar calculations
//! with correct timezone awareness, 야자시 handling, and lunar/solar conversion.
//!
//! # Processing Pipeline
//!
//! 1. Input normalization: if lunar input, convert to solar
//! 2. Timezone identification: determine historical KST/JST period
//! 3. 야자시 handling: if hour >= 23, advance effective_date by 1 day
//! 4. 절기 comparison: adjust time for timezone, determine saju month
//! 5. Year pillar: using 입춘 boundary on effective date
//! 6. Month pillar: using 절기-derived month + year stem (年上起月法)
//! 7. Day pillar: using effective date
//! 8. Hour pillar: using effective day stem + birth hour (日上起時法)
//! 9. Lunar date: attach lunar date of original (non-adjusted) solar date
//! 10. Package into SajuResult

use chrono::{Datelike, Timelike};
use saju_common::types::{BirthDateTime, CalendarType};

use crate::calendar::lunar_solar::{lunar_to_solar, solar_to_lunar};
use crate::calendar::solar_terms::determine_saju_month;
use crate::calendar::timezone::{adjust_to_kst_for_solar_terms, KoreanTimezone};
use crate::calendar::types::{FourPillars, LunarDate, SajuError, SajuResult};

use super::{
    day_pillar::{calculate_day_pillar, effective_date_for_yajasi},
    hour_pillar::calculate_hour_pillar,
    month_pillar::calculate_month_pillar,
    year_pillar::calculate_year_pillar,
};

/// Main entry point: calculate the four pillars (사주팔자) from birth datetime.
///
/// # Parameters
/// - `birth`: Birth date/time with calendar type (solar or lunar)
///
/// # Returns
/// - `SajuResult` containing four pillars, lunar date, solar date, birth time, and timezone note
///
/// # Errors
/// - `SajuError::DateOutOfRange` if the year is outside the supported range (1940-2100)
/// - `SajuError::InvalidLunarDate` if the lunar date is invalid
/// - `SajuError::LeapMonthNotFound` if a non-existent leap month is specified
/// - `SajuError::ConversionError` for other conversion errors
pub fn calculate_four_pillars(birth: &BirthDateTime) -> Result<SajuResult, SajuError> {
    // Step 1: Get solar date (convert from lunar if needed)
    let solar_date = match &birth.calendar_type {
        CalendarType::Solar => birth.date,
        CalendarType::Lunar { is_leap_month } => {
            let lunar = LunarDate {
                year: birth.date.year(),
                month: birth.date.month() as u8,
                day: birth.date.day() as u8,
                is_leap_month: *is_leap_month,
            };
            lunar_to_solar(&lunar)?
        }
    };

    // Step 2: Timezone identification
    let timezone = KoreanTimezone::for_date(solar_date);

    // Step 3: Extract hour/minute (default to noon if time unknown)
    let (birth_hour, birth_minute) = match birth.time {
        Some(time) => (time.hour() as u8, time.minute() as u8),
        None => (12, 0), // Default; hour pillar will be None
    };

    // Step 4: 야자시 handling - advance effective date if hour >= 23
    let effective_date = effective_date_for_yajasi(solar_date, birth_hour);

    // Step 5: Timezone adjustment for 절기 comparison
    let (kst_date, kst_hour, kst_minute) =
        adjust_to_kst_for_solar_terms(effective_date, birth_hour, birth_minute);

    // Step 6: Determine saju month from 절기
    let (saju_month, _saju_year_for_month) = determine_saju_month(
        kst_date.year(),
        kst_date.month() as u8,
        kst_date.day() as u8,
        kst_hour,
        kst_minute,
    )?;

    // Step 7: Year pillar (uses 입춘 boundary)
    let year_pillar = calculate_year_pillar(kst_date, kst_hour, kst_minute)?;

    // Step 8: Month pillar (年上起月法)
    let month_pillar = calculate_month_pillar(year_pillar.stem, saju_month);

    // Step 9: Day pillar (uses effective date)
    let day_pillar = calculate_day_pillar(effective_date);

    // Step 10: Hour pillar (only if birth time is known)
    let hour_pillar = if birth.time.is_some() {
        Some(calculate_hour_pillar(day_pillar.stem, birth_hour))
    } else {
        None
    };

    // Step 11: Get lunar date for original solar date (not effective_date)
    let lunar_date = solar_to_lunar(solar_date)?;

    Ok(SajuResult {
        pillars: FourPillars {
            year: year_pillar,
            month: month_pillar,
            day: day_pillar,
            hour: hour_pillar,
        },
        lunar_date,
        solar_date,
        birth_time: birth.time,
        timezone_note: timezone.description().to_string(),
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, NaiveTime};

    /// Helper to create a solar BirthDateTime with time
    fn solar_birth(year: i32, month: u32, day: u32, hour: u32, min: u32) -> BirthDateTime {
        BirthDateTime {
            date: NaiveDate::from_ymd_opt(year, month, day).unwrap(),
            time: Some(NaiveTime::from_hms_opt(hour, min, 0).unwrap()),
            calendar_type: CalendarType::Solar,
        }
    }

    /// Helper to create a solar BirthDateTime without time
    fn solar_birth_no_time(year: i32, month: u32, day: u32) -> BirthDateTime {
        BirthDateTime {
            date: NaiveDate::from_ymd_opt(year, month, day).unwrap(),
            time: None,
            calendar_type: CalendarType::Solar,
        }
    }

    /// Helper to create a lunar BirthDateTime with time
    fn lunar_birth(
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        min: u32,
        is_leap: bool,
    ) -> BirthDateTime {
        BirthDateTime {
            date: NaiveDate::from_ymd_opt(year, month, day).unwrap(),
            time: Some(NaiveTime::from_hms_opt(hour, min, 0).unwrap()),
            calendar_type: CalendarType::Lunar {
                is_leap_month: is_leap,
            },
        }
    }

    // --- Basic solar input tests ---

    #[test]
    fn solar_basic_compiles_and_returns() {
        let birth = solar_birth(2024, 2, 10, 8, 30);
        let result = calculate_four_pillars(&birth);
        assert!(result.is_ok());
    }

    #[test]
    fn solar_2024_02_10_0830() {
        // After 입춘 2024 -> saju year 2024
        // (2024-4)%60 = 40 -> 甲辰
        let birth = solar_birth(2024, 2, 10, 8, 30);
        let result = calculate_four_pillars(&birth).unwrap();

        assert_eq!(format!("{}", result.pillars.year), "甲辰");
        assert_eq!(format!("{}", result.pillars.month), "丙寅"); // month 1, year stem 甲
        assert_eq!(result.timezone_note, "KST(UTC+9)");
        assert_eq!(result.solar_date, NaiveDate::from_ymd_opt(2024, 2, 10).unwrap());
        assert!(result.pillars.hour.is_some());
    }

    #[test]
    fn solar_2024_01_01_noon() {
        // Before 입춘 -> saju year 2023
        // (2023-4)%60 = 39 -> 癸卯
        let birth = solar_birth(2024, 1, 1, 12, 0);
        let result = calculate_four_pillars(&birth).unwrap();

        assert_eq!(format!("{}", result.pillars.year), "癸卯");
    }

    #[test]
    fn solar_1984_02_05_midnight() {
        // After 입춘 1984 -> saju year 1984
        // (1984-4)%60 = 0 -> 甲子
        let birth = solar_birth(1984, 2, 5, 0, 0);
        let result = calculate_four_pillars(&birth).unwrap();

        assert_eq!(format!("{}", result.pillars.year), "甲子");
        assert_eq!(format!("{}", result.pillars.month), "丙寅");
    }

    #[test]
    fn solar_2000_06_15_1400() {
        // After 입춘 2000 -> (2000-4)%60 = 16 -> 庚辰
        let birth = solar_birth(2000, 6, 15, 14, 0);
        let result = calculate_four_pillars(&birth).unwrap();

        assert_eq!(format!("{}", result.pillars.year), "庚辰");
        assert_eq!(format!("{}", result.pillars.month), "壬午"); // month 5 (after 망종)
    }

    // --- 야자시 tests ---

    #[test]
    fn yajasi_different_day_pillar() {
        // 22:59 and 23:00 on the same date should produce different day pillars
        let before = solar_birth(2024, 3, 15, 22, 59);
        let after = solar_birth(2024, 3, 15, 23, 0);

        let r_before = calculate_four_pillars(&before).unwrap();
        let r_after = calculate_four_pillars(&after).unwrap();

        // Day pillars should differ (23:00 advances effective date)
        assert_ne!(r_before.pillars.day, r_after.pillars.day);
        // After should be the next day's pillar
        assert_eq!(
            (r_before.pillars.day.index() + 1) % 60,
            r_after.pillars.day.index()
        );
    }

    #[test]
    fn yajasi_hour_pillar_is_ja() {
        // 23:30 -> 子시
        let birth = solar_birth(2024, 3, 15, 23, 30);
        let result = calculate_four_pillars(&birth).unwrap();

        assert_eq!(
            result.pillars.hour.unwrap().branch,
            crate::calendar::types::EarthlyBranch::Ja
        );
    }

    #[test]
    fn yajasi_year_boundary() {
        // 2024-12-31 23:00 -> effective date 2025-01-01
        // But 2025-01-01 is before 입춘 2025, so saju year is still 2024
        let birth = solar_birth(2024, 12, 31, 23, 0);
        let result = calculate_four_pillars(&birth).unwrap();

        assert_eq!(format!("{}", result.pillars.year), "甲辰"); // 2024 year
        // Day pillar should be for 2025-01-01
        let expected_day = calculate_day_pillar(NaiveDate::from_ymd_opt(2025, 1, 1).unwrap());
        assert_eq!(result.pillars.day, expected_day);
    }

    #[test]
    fn yajasi_jeolgi_boundary_day() {
        // Test 야자시 on a date near a 절기 boundary
        // 2024-03-05 23:30 -> effective 2024-03-06 (around 경칩)
        let birth = solar_birth(2024, 3, 5, 23, 30);
        let result = calculate_four_pillars(&birth).unwrap();
        assert!(result.pillars.year.is_valid());
        assert!(result.pillars.month.is_valid());
        assert!(result.pillars.day.is_valid());
    }

    // --- Timezone tests ---

    #[test]
    fn timezone_jst_period() {
        let birth = solar_birth(1944, 1, 15, 10, 0);
        let result = calculate_four_pillars(&birth).unwrap();
        assert_eq!(result.timezone_note, "JST(UTC+9)");
    }

    #[test]
    fn timezone_kst830_period() {
        let birth = solar_birth(1955, 6, 15, 10, 0);
        let result = calculate_four_pillars(&birth).unwrap();
        assert_eq!(result.timezone_note, "KST(UTC+8:30)");
    }

    #[test]
    fn timezone_kst900_period() {
        let birth = solar_birth(1962, 1, 1, 10, 0);
        let result = calculate_four_pillars(&birth).unwrap();
        assert_eq!(result.timezone_note, "KST(UTC+9)");
    }

    #[test]
    fn timezone_modern() {
        let birth = solar_birth(2024, 6, 15, 10, 0);
        let result = calculate_four_pillars(&birth).unwrap();
        assert_eq!(result.timezone_note, "KST(UTC+9)");
    }

    // --- Lunar input tests ---

    #[test]
    fn lunar_input_converts_to_solar() {
        // Lunar 2024-01-01 = Solar 2024-02-10 (설날)
        let lunar = lunar_birth(2024, 1, 1, 8, 30, false);
        let solar = solar_birth(2024, 2, 10, 8, 30);

        let r_lunar = calculate_four_pillars(&lunar).unwrap();
        let r_solar = calculate_four_pillars(&solar).unwrap();

        // Same pillars since they're the same actual date
        assert_eq!(r_lunar.pillars, r_solar.pillars);
        assert_eq!(r_lunar.solar_date, r_solar.solar_date);
    }

    #[test]
    fn lunar_input_solar_date_stored() {
        // Lunar input should store solar date in result
        let birth = lunar_birth(2024, 1, 1, 8, 30, false);
        let result = calculate_four_pillars(&birth).unwrap();

        // Solar date should be 2024-02-10 (설날 2024)
        assert_eq!(result.solar_date, NaiveDate::from_ymd_opt(2024, 2, 10).unwrap());
    }

    #[test]
    fn lunar_date_attached_to_result() {
        // For solar input, the result should contain the corresponding lunar date
        let birth = solar_birth(2024, 2, 10, 8, 30);
        let result = calculate_four_pillars(&birth).unwrap();

        assert_eq!(result.lunar_date.year, 2024);
        assert_eq!(result.lunar_date.month, 1);
        assert_eq!(result.lunar_date.day, 1);
        assert!(!result.lunar_date.is_leap_month);
    }

    // --- Time unknown tests ---

    #[test]
    fn time_unknown_hour_is_none() {
        let birth = solar_birth_no_time(2024, 2, 10);
        let result = calculate_four_pillars(&birth).unwrap();

        assert!(result.pillars.hour.is_none());
        assert!(result.birth_time.is_none());
    }

    #[test]
    fn time_unknown_three_pillars_valid() {
        let birth = solar_birth_no_time(2024, 2, 10);
        let result = calculate_four_pillars(&birth).unwrap();

        assert!(result.pillars.year.is_valid());
        assert!(result.pillars.month.is_valid());
        assert!(result.pillars.day.is_valid());
    }

    #[test]
    fn time_unknown_display() {
        let birth = solar_birth_no_time(2024, 2, 10);
        let result = calculate_four_pillars(&birth).unwrap();

        let display = format!("{}", result.pillars);
        assert!(display.ends_with("??"));
    }

    // --- Error cases ---

    #[test]
    fn error_year_out_of_range_low() {
        let birth = solar_birth(1939, 6, 1, 10, 0);
        let result = calculate_four_pillars(&birth);
        assert!(result.is_err());
    }

    #[test]
    fn error_year_out_of_range_high() {
        let birth = solar_birth(2101, 6, 1, 10, 0);
        let result = calculate_four_pillars(&birth);
        assert!(result.is_err());
    }

    // --- Additional verification cases ---

    #[test]
    fn solar_1960_01_05_early() {
        // Before 입춘 1960 -> saju year 1959
        // (1959-4)%60 = 35 -> 己亥
        let birth = solar_birth(1960, 1, 5, 6, 0);
        let result = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", result.pillars.year), "己亥");
    }

    #[test]
    fn solar_1990_07_20() {
        // After 입춘 1990 -> saju year 1990
        // (1990-4)%60 = 26 -> 庚午
        let birth = solar_birth(1990, 7, 20, 18, 0);
        let result = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", result.pillars.year), "庚午");
    }

    #[test]
    fn solar_2050_date() {
        // After 입춘 2050 -> saju year 2050
        // (2050-4)%60 = 46 -> 庚午
        let birth = solar_birth(2050, 6, 15, 12, 0);
        let result = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", result.pillars.year), "庚午");
        assert!(result.pillars.year.is_valid());
        assert!(result.pillars.month.is_valid());
        assert!(result.pillars.day.is_valid());
        assert!(result.pillars.hour.unwrap().is_valid());
    }

    #[test]
    fn boundary_1940_start_of_range() {
        let birth = solar_birth(1940, 3, 15, 9, 0);
        let result = calculate_four_pillars(&birth);
        assert!(result.is_ok());
    }

    #[test]
    fn boundary_2100_end_of_range() {
        let birth = solar_birth(2100, 6, 1, 12, 0);
        let result = calculate_four_pillars(&birth);
        assert!(result.is_ok());
    }

    #[test]
    fn all_pillars_valid_across_dates() {
        let test_cases = [
            (1984, 2, 5, 0, 0),
            (2000, 6, 15, 14, 0),
            (2024, 1, 1, 12, 0),
            (2024, 2, 10, 8, 30),
            (1960, 1, 5, 6, 0),
            (1990, 7, 20, 18, 0),
            (2050, 11, 30, 3, 0),
            (1940, 3, 15, 9, 0),
            (1955, 6, 15, 10, 30),
            (1975, 8, 20, 15, 45),
        ];

        for (y, m, d, h, min) in test_cases {
            let birth = solar_birth(y, m, d, h, min);
            let result = calculate_four_pillars(&birth).unwrap();
            assert!(
                result.pillars.year.is_valid(),
                "year pillar invalid for {}-{}-{} {}:{}",
                y, m, d, h, min
            );
            assert!(
                result.pillars.month.is_valid(),
                "month pillar invalid for {}-{}-{} {}:{}",
                y, m, d, h, min
            );
            assert!(
                result.pillars.day.is_valid(),
                "day pillar invalid for {}-{}-{} {}:{}",
                y, m, d, h, min
            );
            if let Some(hp) = result.pillars.hour {
                assert!(
                    hp.is_valid(),
                    "hour pillar invalid for {}-{}-{} {}:{}",
                    y, m, d, h, min
                );
            }
        }
    }

    #[test]
    fn birth_time_preserved_in_result() {
        let t = NaiveTime::from_hms_opt(8, 30, 0).unwrap();
        let birth = solar_birth(2024, 2, 10, 8, 30);
        let result = calculate_four_pillars(&birth).unwrap();
        assert_eq!(result.birth_time, Some(t));
    }
}
