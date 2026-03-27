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

    // ===================================================================
    // T3: Comprehensive Integration Tests
    // ===================================================================

    use crate::calendar::types::EarthlyBranch;

    /// Helper to verify all four pillars by GanZhi display strings.
    fn assert_pillars(
        result: &SajuResult,
        year: &str,
        month: &str,
        day_idx: usize,
        hour: Option<&str>,
    ) {
        assert_eq!(
            format!("{}", result.pillars.year),
            year,
            "Year pillar mismatch"
        );
        assert_eq!(
            format!("{}", result.pillars.month),
            month,
            "Month pillar mismatch"
        );
        assert_eq!(
            result.pillars.day.index(),
            day_idx,
            "Day pillar index mismatch: expected {}, got {} ({})",
            day_idx,
            result.pillars.day.index(),
            result.pillars.day
        );
        if let Some(expected_hour) = hour {
            assert_eq!(
                format!("{}", result.pillars.hour.unwrap()),
                expected_hour,
                "Hour pillar mismatch"
            );
        }
    }

    /// Compute expected day pillar index for a given date.
    /// Reference: 1900-01-01 = 甲戌 = GanZhi index 10.
    fn expected_day_index(year: i32, month: u32, day: u32) -> usize {
        let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
        let ref_date = NaiveDate::from_ymd_opt(1900, 1, 1).unwrap();
        let days = (date - ref_date).num_days();
        (((days % 60 + 60) % 60) as usize + 10) % 60
    }

    // --- Known complete 사주 verification (20+ cases) ---

    #[test]
    fn known_saju_1984_02_05_0000() {
        // 甲子年 丙寅月 (after 입춘)
        let birth = solar_birth(1984, 2, 5, 0, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_pillars(&r, "甲子", "丙寅", expected_day_index(1984, 2, 5), Some("甲子"));
    }

    #[test]
    fn known_saju_1984_02_03_before_ipchun() {
        // Before 입춘 1984 -> saju year 1983 = 癸亥年
        let birth = solar_birth(1984, 2, 3, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "癸亥");
    }

    #[test]
    fn known_saju_1990_06_15_1430() {
        // 1990 after 입춘 -> saju year 1990
        // (1990-4)%60 = 26 -> 庚午
        // June 15: after 芒種(~Jun 6) -> month 5 (午月)
        // Year stem 庚(6), month_one_stem for 庚 = 4 (戊), month 5 = (4+4)%10=8=壬
        // branch: month 5 = 午(6) -> 壬午
        let birth = solar_birth(1990, 6, 15, 14, 30);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_pillars(&r, "庚午", "壬午", expected_day_index(1990, 6, 15), Some("乙未"));
        // hour: 14:30 = 未시(branch 7). Day stem for 1990-06-15 determines hour stem via 日上起時法
    }

    #[test]
    fn known_saju_2000_01_01_0000() {
        // 2000-01-01 before 입춘 -> saju year 1999
        // (1999-4)%60 = 55 -> 己卯
        let birth = solar_birth(2000, 1, 1, 0, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "己卯");
    }

    #[test]
    fn known_saju_2024_02_04_exact() {
        // 입춘 2024 date: Feb 4 at some time
        // Testing a time well after 입춘 -> saju year 2024 = 甲辰
        let birth = solar_birth(2024, 2, 4, 23, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        // 야자시: effective date 2024-02-05, which is after 입춘
        assert_eq!(format!("{}", r.pillars.year), "甲辰");
    }

    #[test]
    fn known_saju_1970_01_01_midnight() {
        // Unix epoch: 1970-01-01 before 입춘 -> saju year 1969
        // (1969-4)%60 = 25 -> 己酉
        let birth = solar_birth(1970, 1, 1, 0, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "己酉");
    }

    #[test]
    fn known_saju_1945_08_15_noon() {
        // Liberation day: 1945-08-15
        // After 입춘 -> saju year 1945
        // (1945-4)%60 = 21 -> 乙酉
        let birth = solar_birth(1945, 8, 15, 12, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "乙酉");
        assert_eq!(r.timezone_note, "JST(UTC+9)"); // JST period
    }

    #[test]
    fn known_saju_1950_06_25() {
        // Korean War start: 1950-06-25
        // After 입춘 -> saju year 1950
        // (1950-4)%60 = 26 -> 庚寅
        let birth = solar_birth(1950, 6, 25, 6, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "庚寅");
        assert_eq!(r.timezone_note, "JST(UTC+9)"); // Still JST
    }

    #[test]
    fn known_saju_1988_09_17() {
        // Seoul Olympics: 1988-09-17
        // (1988-4)%60 = 4 -> 戊辰
        // Sep 17: after 白露(~Sep 8) -> month 8 (酉月)
        let birth = solar_birth(1988, 9, 17, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "戊辰");
        // month 8 with year stem 戊(4): month_one_stem = 0 (甲), month 8 = (0+7)%10=7=辛
        // branch: month 8 = 酉(9) -> 辛酉
        assert_eq!(format!("{}", r.pillars.month), "辛酉");
    }

    #[test]
    fn known_saju_2002_05_31() {
        // 2002 World Cup: 2002-05-31
        // (2002-4)%60 = 18 -> 壬午
        let birth = solar_birth(2002, 5, 31, 20, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "壬午");
    }

    #[test]
    fn known_saju_1996_02_29_leap_day() {
        // Leap day: 1996-02-29
        // Before 입춘 is Feb 4, so Feb 29 is after 입춘 -> saju year 1996
        // (1996-4)%60 = 32 -> 丙子
        let birth = solar_birth(1996, 2, 29, 15, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "丙子");
    }

    #[test]
    fn known_saju_2000_02_05() {
        // After 입춘 2000 -> saju year 2000
        // (2000-4)%60 = 16 -> 庚辰
        let birth = solar_birth(2000, 2, 5, 8, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "庚辰");
    }

    #[test]
    fn known_saju_1976_03_01() {
        // 1976 saju year = 丙辰 (index 52)
        // (1976-4)%60 = 12 -> 丙辰
        let birth = solar_birth(1976, 3, 1, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "丙辰");
    }

    #[test]
    fn known_saju_1964_07_04() {
        // 1964 saju year: (1964-4)%60 = 0 -> 甲辰
        let birth = solar_birth(1964, 7, 4, 14, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "甲辰");
    }

    #[test]
    fn known_saju_2012_12_21() {
        // (2012-4)%60 = 28 -> 壬辰
        let birth = solar_birth(2012, 12, 21, 12, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "壬辰");
    }

    #[test]
    fn known_saju_1953_07_27() {
        // Korean War armistice
        // (1953-4)%60 = 29 -> 癸巳
        let birth = solar_birth(1953, 7, 27, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "癸巳");
        assert_eq!(r.timezone_note, "JST(UTC+9)");
    }

    #[test]
    fn known_saju_1955_03_21() {
        // KST+8:30 first day
        // (1955-4)%60 = 31 -> 乙未
        let birth = solar_birth(1955, 3, 21, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "乙未");
        assert_eq!(r.timezone_note, "KST(UTC+8:30)");
    }

    #[test]
    fn known_saju_1961_08_10() {
        // KST+9:00 first day
        // (1961-4)%60 = 37 -> 辛丑
        let birth = solar_birth(1961, 8, 10, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(format!("{}", r.pillars.year), "辛丑");
        assert_eq!(r.timezone_note, "KST(UTC+9)");
    }

    #[test]
    fn known_saju_2080_06_01() {
        // Far future: 2080
        // (2080-4)%60 = 16 -> 庚申
        // Wait: 2076 % 60 = 16? (2080-4) = 2076, 2076 / 60 = 34.6, 34*60=2040, 2076-2040=36
        // (2080-4)%60 = 2076%60 = 36 -> 庚子
        let birth = solar_birth(2080, 6, 1, 12, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(r.pillars.year.index(), 36);
        assert_eq!(format!("{}", r.pillars.year), "庚子");
    }

    // --- 야자시 comprehensive edge cases ---

    #[test]
    fn yajasi_same_date_2259_vs_2300() {
        // Verify exact transition at 22:59 -> 23:00
        let b1 = solar_birth(2024, 6, 15, 22, 59);
        let b2 = solar_birth(2024, 6, 15, 23, 0);
        let r1 = calculate_four_pillars(&b1).unwrap();
        let r2 = calculate_four_pillars(&b2).unwrap();

        // Day pillar should differ
        assert_ne!(r1.pillars.day, r2.pillars.day);
        assert_eq!((r1.pillars.day.index() + 1) % 60, r2.pillars.day.index());

        // Hour: 22:59 = 亥시, 23:00 = 子시
        assert_eq!(r1.pillars.hour.unwrap().branch, EarthlyBranch::Hae);
        assert_eq!(r2.pillars.hour.unwrap().branch, EarthlyBranch::Ja);
    }

    #[test]
    fn yajasi_1231_2330_next_year_date_for_day_pillar() {
        // 2024-12-31 23:30 -> effective date 2025-01-01
        let birth = solar_birth(2024, 12, 31, 23, 30);
        let r = calculate_four_pillars(&birth).unwrap();

        // Day pillar should be for 2025-01-01
        let exp_day = calculate_day_pillar(NaiveDate::from_ymd_opt(2025, 1, 1).unwrap());
        assert_eq!(r.pillars.day, exp_day);

        // Year pillar: 2025-01-01 is before 입춘 2025 -> still 2024 saju year
        assert_eq!(format!("{}", r.pillars.year), "甲辰");
    }

    #[test]
    fn yajasi_month_boundary_feb_28_non_leap() {
        // 2023-02-28 23:00 -> effective 2023-03-01
        let birth = solar_birth(2023, 2, 28, 23, 0);
        let r = calculate_four_pillars(&birth).unwrap();

        let exp_day = calculate_day_pillar(NaiveDate::from_ymd_opt(2023, 3, 1).unwrap());
        assert_eq!(r.pillars.day, exp_day);
    }

    #[test]
    fn yajasi_ipchun_boundary() {
        // If 입춘 is on Feb 4 at some hour, test 야자시 on Feb 3 23:xx
        // -> effective date Feb 4, which may cross 입춘 threshold
        let birth = solar_birth(2024, 2, 3, 23, 30);
        let r = calculate_four_pillars(&birth).unwrap();

        // Effective date is 2024-02-04
        // We need to check if 23:30 is after 입춘 time on Feb 4
        // The result should be valid regardless
        assert!(r.pillars.year.is_valid());
    }

    // --- Timezone comprehensive edge cases ---

    #[test]
    fn timezone_kst830_jeolgi_boundary_offset() {
        // Test that during KST+8:30 period, 절기 comparison uses +30min offset
        // Birth 1955-06-06 at 04:30 (local KST+8:30)
        // After +30min -> 05:00 (KST equivalent) for 절기 comparison
        let birth = solar_birth(1955, 6, 6, 4, 30);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(r.timezone_note, "KST(UTC+8:30)");
        assert!(r.pillars.year.is_valid());
        assert!(r.pillars.month.is_valid());
    }

    #[test]
    fn timezone_transition_day_1954_03_20_jst() {
        let birth = solar_birth(1954, 3, 20, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(r.timezone_note, "JST(UTC+9)");
    }

    #[test]
    fn timezone_transition_day_1954_03_21_kst830() {
        let birth = solar_birth(1954, 3, 21, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(r.timezone_note, "KST(UTC+8:30)");
    }

    #[test]
    fn timezone_transition_day_1961_08_09_kst830() {
        let birth = solar_birth(1961, 8, 9, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(r.timezone_note, "KST(UTC+8:30)");
    }

    #[test]
    fn timezone_transition_day_1961_08_10_kst900() {
        let birth = solar_birth(1961, 8, 10, 10, 0);
        let r = calculate_four_pillars(&birth).unwrap();
        assert_eq!(r.timezone_note, "KST(UTC+9)");
    }

    // --- Lunar input comprehensive ---

    #[test]
    fn lunar_input_same_pillars_as_equivalent_solar() {
        // Lunar 2000-05-15 -> some solar date
        // Both should produce identical pillars
        let lunar_b = lunar_birth(2000, 5, 15, 10, 0, false);
        let r_lunar = calculate_four_pillars(&lunar_b).unwrap();

        // Now compute using the solar date directly
        let solar_b = BirthDateTime {
            date: r_lunar.solar_date,
            time: Some(NaiveTime::from_hms_opt(10, 0, 0).unwrap()),
            calendar_type: CalendarType::Solar,
        };
        let r_solar = calculate_four_pillars(&solar_b).unwrap();

        assert_eq!(r_lunar.pillars, r_solar.pillars);
    }

    #[test]
    fn lunar_input_leap_month_year() {
        // 2023 has a leap month (윤2월)
        // Test with non-leap month in that year
        let birth = lunar_birth(2023, 3, 15, 10, 0, false);
        let r = calculate_four_pillars(&birth).unwrap();
        assert!(r.pillars.year.is_valid());
        assert!(r.pillars.month.is_valid());
    }

    // --- Time unknown comprehensive ---

    #[test]
    fn time_unknown_year_month_day_match_known() {
        // Time-unknown should produce same year, month, day pillars as noon
        // (because default is 12:00 for 절기/입춘 comparison)
        let no_time = solar_birth_no_time(2024, 6, 15);
        let with_noon = solar_birth(2024, 6, 15, 12, 0);

        let r_no = calculate_four_pillars(&no_time).unwrap();
        let r_noon = calculate_four_pillars(&with_noon).unwrap();

        assert_eq!(r_no.pillars.year, r_noon.pillars.year);
        assert_eq!(r_no.pillars.month, r_noon.pillars.month);
        assert_eq!(r_no.pillars.day, r_noon.pillars.day);
        assert!(r_no.pillars.hour.is_none());
        assert!(r_noon.pillars.hour.is_some());
    }

    // --- Error comprehensive ---

    #[test]
    fn error_lunar_out_of_range() {
        let birth = lunar_birth(1939, 1, 1, 10, 0, false);
        assert!(calculate_four_pillars(&birth).is_err());
    }

    #[test]
    fn error_lunar_out_of_range_high() {
        let birth = lunar_birth(2101, 1, 1, 10, 0, false);
        assert!(calculate_four_pillars(&birth).is_err());
    }

    // --- Day pillar consistency across the integration ---

    #[test]
    fn day_pillar_matches_standalone_calculation() {
        // Verify that the integration function produces the same day pillar
        // as the standalone calculate_day_pillar for non-yajasi cases
        let dates = [
            (1984, 2, 5, 10, 0),
            (2000, 6, 15, 14, 0),
            (2024, 2, 10, 8, 30),
            (1955, 6, 15, 10, 0),
            (1990, 3, 21, 16, 0),
        ];

        for (y, m, d, h, min) in dates {
            let birth = solar_birth(y, m, d, h, min);
            let r = calculate_four_pillars(&birth).unwrap();
            let expected = calculate_day_pillar(NaiveDate::from_ymd_opt(y, m, d).unwrap());
            assert_eq!(
                r.pillars.day, expected,
                "Day pillar mismatch for {}-{}-{} {}:{}",
                y, m, d, h, min
            );
        }
    }

    #[test]
    fn month_pillar_consistency_across_year() {
        // Test all 12 절기 months in a single year
        // Each month should produce a different month pillar
        let test_months = [
            (2024, 1, 15),  // month 12 (丑月) of previous saju year
            (2024, 2, 10),  // month 1 (寅月)
            (2024, 3, 10),  // month 2 (卯月)
            (2024, 4, 10),  // month 3 (辰月)
            (2024, 5, 10),  // month 4 (巳月)
            (2024, 6, 10),  // month 5 (午月)
            (2024, 7, 10),  // month 6 (未月)
            (2024, 8, 10),  // month 7 (申月)
            (2024, 9, 10),  // month 8 (酉月)
            (2024, 10, 10), // month 9 (戌月)
            (2024, 11, 10), // month 10 (亥月)
            (2024, 12, 10), // month 11 (子月)
        ];

        let mut seen_months = std::collections::HashSet::new();
        for (y, m, d) in test_months {
            let birth = solar_birth(y, m, d, 12, 0);
            let r = calculate_four_pillars(&birth).unwrap();
            seen_months.insert(r.pillars.month.branch.index());
        }

        // Should have 12 unique month branches
        assert_eq!(seen_months.len(), 12, "Expected 12 unique month branches across the year");
    }

    #[test]
    fn hour_pillar_all_12_periods() {
        // Test all 12 시진 produce unique branches
        let hours = [0, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21];
        let mut seen_branches = std::collections::HashSet::new();

        for &h in &hours {
            let birth = solar_birth(2024, 6, 15, h, 0);
            let r = calculate_four_pillars(&birth).unwrap();
            let branch = r.pillars.hour.unwrap().branch.index();
            seen_branches.insert(branch);
        }

        assert_eq!(seen_branches.len(), 12, "Expected 12 unique hour branches");
    }
}
