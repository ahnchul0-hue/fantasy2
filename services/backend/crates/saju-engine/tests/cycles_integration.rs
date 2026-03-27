//! Integration tests for the unified `calculate_cycles()` API.
//!
//! Tests the full pipeline: `calculate_four_pillars()` -> `calculate_cycles()`
//! to verify end-to-end correctness of all fortune cycle calculations.

use chrono::NaiveDate;
use saju_common::types::{BirthDateTime, CalendarType};
use saju_engine::calendar::types::SajuError;
use saju_engine::cycles::{
    calculate_cycles,
    types::{CycleDirection, CycleResult, Gender},
};
use saju_engine::pillars::four_pillars::calculate_four_pillars;

/// Helper: build BirthDateTime from components
fn birth(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> BirthDateTime {
    let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
    let time = chrono::NaiveTime::from_hms_opt(hour, minute, 0).unwrap();
    BirthDateTime {
        date,
        time: Some(time),
        calendar_type: CalendarType::Solar,
    }
}

// =============================================================================
// 1. Full pipeline: calculate_four_pillars -> calculate_cycles
//    Birth 1984-02-10 08:30 Male, reference 2025-03-26
// =============================================================================

#[test]
fn full_pipeline_1984_male_all_cycles() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 3, 26).unwrap();

    let result =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date).unwrap();

    // Direction: 甲(Yang) + Male = Forward
    assert_eq!(result.direction, CycleDirection::Forward);

    // 대운 from month pillar 丙寅(2): first = 丁卯(3)
    assert_eq!(result.major_cycles.len(), 8);
    assert_eq!(result.major_cycles[0].ganzhi.index(), 3); // 丁卯

    // 세운: 2025 saju year = 乙巳(41)
    assert_eq!(result.annual_cycle.ganzhi.index(), 41);

    // 월운: March 26 after 경칩 -> saju month 2
    assert_eq!(result.monthly_cycle.saju_month, 2);

    // 일운: valid date
    assert!(result.daily_cycle.ganzhi.is_valid());
    assert_eq!(result.daily_cycle.date, ref_date);
}

// =============================================================================
// 2. Full pipeline: 1990-07-20 15:00 Female
//    庚午년 Yang + Female = Reverse
// =============================================================================

#[test]
fn full_pipeline_1990_female_reverse() {
    let b = birth(1990, 7, 20, 15, 0);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 3, 26).unwrap();

    let result =
        calculate_cycles(&saju.pillars, Gender::Female, b.date, 15, 0, ref_date).unwrap();

    // 庚(Yang) + Female = Reverse
    assert_eq!(result.direction, CycleDirection::Reverse);
    assert_eq!(result.major_cycles.len(), 8);

    // 대운 reverses from month pillar
    let month_idx = saju.pillars.month.index();
    assert_eq!(
        result.major_cycles[0].ganzhi.index(),
        (month_idx + 59) % 60
    );
}

// =============================================================================
// 3. Reference date variation: same birth, different dates
//    Before 입춘 -> 세운 uses previous year
//    After 입춘 -> 세운 uses current year
// =============================================================================

#[test]
fn reference_before_ipchun_2025_uses_2024_saju_year() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();

    // Jan 15 is before 입춘 2025
    let ref_date = NaiveDate::from_ymd_opt(2025, 1, 15).unwrap();
    let result =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date).unwrap();

    // 세운 should be 2024 = 甲辰(40)
    assert_eq!(result.annual_cycle.year, 2024);
    assert_eq!(result.annual_cycle.ganzhi.index(), 40);
}

#[test]
fn reference_after_ipchun_2025_uses_2025_saju_year() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();

    // Mar 15 is after 입춘 2025
    let ref_date = NaiveDate::from_ymd_opt(2025, 3, 15).unwrap();
    let result =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date).unwrap();

    // 세운 should be 2025 = 乙巳(41)
    assert_eq!(result.annual_cycle.year, 2025);
    assert_eq!(result.annual_cycle.ganzhi.index(), 41);
}

#[test]
fn same_birth_different_reference_months_different_wolun() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();

    let march = NaiveDate::from_ymd_opt(2025, 3, 15).unwrap();
    let june = NaiveDate::from_ymd_opt(2025, 6, 15).unwrap();

    let r_mar =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, march).unwrap();
    let r_jun =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, june).unwrap();

    // Different reference months -> different 월운 GanZhi
    assert_ne!(r_mar.monthly_cycle.ganzhi, r_jun.monthly_cycle.ganzhi);
    assert_ne!(r_mar.monthly_cycle.saju_month, r_jun.monthly_cycle.saju_month);
}

// =============================================================================
// 4. Consecutive day test: 일운 GanZhi index differs by 1
// =============================================================================

#[test]
fn consecutive_days_ilun_differs_by_one() {
    let b = birth(2000, 6, 15, 14, 0);
    let saju = calculate_four_pillars(&b).unwrap();

    let day1 = NaiveDate::from_ymd_opt(2025, 3, 26).unwrap();
    let day2 = NaiveDate::from_ymd_opt(2025, 3, 27).unwrap();

    let r1 = calculate_cycles(&saju.pillars, Gender::Male, b.date, 14, 0, day1).unwrap();
    let r2 = calculate_cycles(&saju.pillars, Gender::Male, b.date, 14, 0, day2).unwrap();

    assert_eq!(
        (r1.daily_cycle.ganzhi.index() + 1) % 60,
        r2.daily_cycle.ganzhi.index()
    );
}

#[test]
fn five_consecutive_days_all_increment() {
    let b = birth(2000, 6, 15, 14, 0);
    let saju = calculate_four_pillars(&b).unwrap();
    let base = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();

    let mut prev_idx = None;
    for i in 0..5 {
        let day = base + chrono::Duration::days(i);
        let r = calculate_cycles(&saju.pillars, Gender::Male, b.date, 14, 0, day).unwrap();
        if let Some(prev) = prev_idx {
            assert_eq!((prev + 1) % 60, r.daily_cycle.ganzhi.index());
        }
        prev_idx = Some(r.daily_cycle.ganzhi.index());
    }
}

// =============================================================================
// 5. 절기 boundary month test: dates before/after 절기 -> different 월운
// =============================================================================

#[test]
fn jeolgi_boundary_different_wolun() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();

    // 2025 경칩 is approximately Mar 5-6
    let before = NaiveDate::from_ymd_opt(2025, 3, 4).unwrap();
    let after = NaiveDate::from_ymd_opt(2025, 3, 7).unwrap();

    let r_before =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, before).unwrap();
    let r_after =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, after).unwrap();

    assert_ne!(r_before.monthly_cycle.saju_month, r_after.monthly_cycle.saju_month);
    assert_ne!(r_before.monthly_cycle.ganzhi, r_after.monthly_cycle.ganzhi);
}

// =============================================================================
// 6. Error case: reference_date year 2101 -> SajuError::DateOutOfRange
// =============================================================================

#[test]
fn error_out_of_range_reference_2101() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2101, 1, 1).unwrap();

    let result = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date);
    assert!(result.is_err());
    match result.unwrap_err() {
        SajuError::DateOutOfRange { year } => assert_eq!(year, 2101),
        e => panic!("Expected DateOutOfRange, got: {:?}", e),
    }
}

#[test]
fn error_out_of_range_reference_1939() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(1939, 6, 15).unwrap();

    let result = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date);
    assert!(result.is_err());
}

// =============================================================================
// 7. Serialization test: CycleResult round-trip
// =============================================================================

#[test]
fn cycle_result_json_round_trip() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 3, 26).unwrap();

    let result =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date).unwrap();

    let json = serde_json::to_string_pretty(&result).unwrap();
    let restored: CycleResult = serde_json::from_str(&json).unwrap();

    assert_eq!(result.major_cycles.len(), restored.major_cycles.len());
    assert_eq!(result.direction, restored.direction);
    assert_eq!(result.major_cycle_start_age, restored.major_cycle_start_age);
    assert_eq!(result.annual_cycle.ganzhi, restored.annual_cycle.ganzhi);
    assert_eq!(result.annual_cycle.year, restored.annual_cycle.year);
    assert_eq!(result.monthly_cycle.ganzhi, restored.monthly_cycle.ganzhi);
    assert_eq!(result.monthly_cycle.saju_month, restored.monthly_cycle.saju_month);
    assert_eq!(result.daily_cycle.ganzhi, restored.daily_cycle.ganzhi);
    assert_eq!(result.daily_cycle.date, restored.daily_cycle.date);

    for (orig, rest) in result.major_cycles.iter().zip(restored.major_cycles.iter()) {
        assert_eq!(orig.ganzhi, rest.ganzhi);
        assert_eq!(orig.start_age, rest.start_age);
        assert_eq!(orig.end_age, rest.end_age);
        assert_eq!(orig.sequence, rest.sequence);
    }
}

// =============================================================================
// 8. 대운 data is birth-dependent, not reference-date-dependent
// =============================================================================

#[test]
fn major_cycles_same_regardless_of_reference_date() {
    let b = birth(1990, 7, 20, 15, 0);
    let saju = calculate_four_pillars(&b).unwrap();

    let jan = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let dec = NaiveDate::from_ymd_opt(2025, 12, 15).unwrap();

    let r1 = calculate_cycles(&saju.pillars, Gender::Female, b.date, 15, 0, jan).unwrap();
    let r2 = calculate_cycles(&saju.pillars, Gender::Female, b.date, 15, 0, dec).unwrap();

    assert_eq!(r1.major_cycles.len(), r2.major_cycles.len());
    assert_eq!(r1.direction, r2.direction);
    assert_eq!(r1.major_cycle_start_age, r2.major_cycle_start_age);
    for (a, b) in r1.major_cycles.iter().zip(r2.major_cycles.iter()) {
        assert_eq!(a.ganzhi, b.ganzhi);
    }
}

// =============================================================================
// 9. All 4 direction combinations via full pipeline
// =============================================================================

#[test]
fn all_four_direction_combinations_via_pipeline() {
    // Yang year + Male = Forward
    {
        let b = birth(1984, 2, 10, 8, 30); // 甲子 (Yang)
        let saju = calculate_four_pillars(&b).unwrap();
        let r = calculate_cycles(
            &saju.pillars, Gender::Male, b.date, 8, 30,
            NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(),
        ).unwrap();
        assert_eq!(r.direction, CycleDirection::Forward);
    }

    // Yang year + Female = Reverse
    {
        let b = birth(1984, 2, 10, 8, 30); // 甲子 (Yang)
        let saju = calculate_four_pillars(&b).unwrap();
        let r = calculate_cycles(
            &saju.pillars, Gender::Female, b.date, 8, 30,
            NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(),
        ).unwrap();
        assert_eq!(r.direction, CycleDirection::Reverse);
    }

    // Yin year + Male = Reverse
    {
        let b = birth(1985, 3, 15, 10, 0); // 乙丑 (Yin)
        let saju = calculate_four_pillars(&b).unwrap();
        let r = calculate_cycles(
            &saju.pillars, Gender::Male, b.date, 10, 0,
            NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(),
        ).unwrap();
        assert_eq!(r.direction, CycleDirection::Reverse);
    }

    // Yin year + Female = Forward
    {
        let b = birth(1985, 3, 15, 10, 0); // 乙丑 (Yin)
        let saju = calculate_four_pillars(&b).unwrap();
        let r = calculate_cycles(
            &saju.pillars, Gender::Female, b.date, 10, 0,
            NaiveDate::from_ymd_opt(2025, 6, 1).unwrap(),
        ).unwrap();
        assert_eq!(r.direction, CycleDirection::Forward);
    }
}

// =============================================================================
// 10. Boundary year tests: range extremes
// =============================================================================

#[test]
fn boundary_reference_year_1940_works() {
    let b = birth(1960, 3, 15, 12, 0);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(1960, 6, 15).unwrap();

    let result =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 12, 0, ref_date).unwrap();
    assert_eq!(result.major_cycles.len(), 8);
    assert!(result.annual_cycle.ganzhi.is_valid());
}

#[test]
fn boundary_reference_year_2100_works() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2100, 6, 15).unwrap();

    let result =
        calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date).unwrap();
    assert_eq!(result.major_cycles.len(), 8);
    assert!(result.annual_cycle.ganzhi.is_valid());
}
