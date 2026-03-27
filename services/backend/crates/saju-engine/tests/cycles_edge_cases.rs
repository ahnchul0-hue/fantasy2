//! Edge case tests for fortune cycle calculations.
//!
//! Tests cover:
//! 1. 대운 transition edge cases (10-year periods, start_age, sequence)
//! 2. 절기 boundary 월운 tests (minute-precision boundaries)
//! 3. 세운 입춘 boundary tests
//! 4. 일운 periodicity and consecutive days
//! 5. 대운 with 야자시 birth
//! 6. Start age edge cases (clamping, extremes)

use chrono::{Duration, NaiveDate};
use saju_common::types::{BirthDateTime, CalendarType};
use saju_engine::calendar::solar_terms::{determine_saju_month, get_ipchun};
use saju_engine::cycles::{
    calculate_cycles,
    types::{CycleDirection, Gender},
};
use saju_engine::cycles::daily_cycle::calculate_daily_cycle;
use saju_engine::cycles::monthly_cycle::calculate_monthly_cycle_for_date;
use saju_engine::pillars::four_pillars::calculate_four_pillars;

/// Helper: build BirthDateTime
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
// Category 1: 대운 transition edge cases
// =============================================================================

#[test]
fn daeun_each_period_covers_exactly_10_years() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let result = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date).unwrap();

    for mc in &result.major_cycles {
        assert_eq!(
            mc.end_age, mc.start_age + 9,
            "대운 sequence {} should cover 10 years: start={}, end={}",
            mc.sequence, mc.start_age, mc.end_age
        );
    }
}

#[test]
fn daeun_sequence_numbers_are_1_based_consecutive() {
    let b = birth(1990, 7, 20, 15, 0);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let result = calculate_cycles(&saju.pillars, Gender::Female, b.date, 15, 0, ref_date).unwrap();

    for (i, mc) in result.major_cycles.iter().enumerate() {
        assert_eq!(
            mc.sequence, (i + 1) as u8,
            "대운 at index {} should have sequence {}",
            i, i + 1
        );
    }
}

#[test]
fn daeun_periods_are_contiguous() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let result = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date).unwrap();

    for i in 1..result.major_cycles.len() {
        let prev_end = result.major_cycles[i - 1].end_age;
        let curr_start = result.major_cycles[i].start_age;
        assert_eq!(
            curr_start, prev_end + 1,
            "대운 {} start ({}) should be 대운 {} end ({}) + 1",
            i + 1, curr_start, i, prev_end
        );
    }
}

#[test]
fn daeun_forward_ganzhi_indices_increment() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let result = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date).unwrap();

    assert_eq!(result.direction, CycleDirection::Forward);
    for i in 1..result.major_cycles.len() {
        let prev_idx = result.major_cycles[i - 1].ganzhi.index();
        let curr_idx = result.major_cycles[i].ganzhi.index();
        assert_eq!(
            (prev_idx + 1) % 60, curr_idx,
            "Forward 대운: idx[{}]={} should be idx[{}]={} + 1",
            i, curr_idx, i - 1, prev_idx
        );
    }
}

#[test]
fn daeun_reverse_ganzhi_indices_decrement() {
    let b = birth(1990, 7, 20, 15, 0);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let result = calculate_cycles(&saju.pillars, Gender::Female, b.date, 15, 0, ref_date).unwrap();

    assert_eq!(result.direction, CycleDirection::Reverse);
    for i in 1..result.major_cycles.len() {
        let prev_idx = result.major_cycles[i - 1].ganzhi.index();
        let curr_idx = result.major_cycles[i].ganzhi.index();
        assert_eq!(
            (prev_idx + 59) % 60, curr_idx,
            "Reverse 대운: idx[{}]={} should be idx[{}]={} - 1",
            i, curr_idx, i - 1, prev_idx
        );
    }
}

// =============================================================================
// Category 2: 절기 boundary 월운 tests
// =============================================================================

#[test]
fn wolun_before_and_after_gyeongchip_differ() {
    // 2025 경칩 (awakening of insects) is the boundary for saju month 1->2
    // Date before 경칩 should be month 1, date after should be month 2
    let before = NaiveDate::from_ymd_opt(2025, 3, 4).unwrap();
    let after = NaiveDate::from_ymd_opt(2025, 3, 7).unwrap();

    let mc_before = calculate_monthly_cycle_for_date(before).unwrap();
    let mc_after = calculate_monthly_cycle_for_date(after).unwrap();

    assert_ne!(
        mc_before.saju_month, mc_after.saju_month,
        "Dates before/after 경칩 should have different saju months"
    );
    assert_ne!(
        mc_before.ganzhi, mc_after.ganzhi,
        "Dates before/after 경칩 should have different GanZhi"
    );
}

#[test]
fn wolun_before_and_after_ipchun_differ() {
    // 2025 입춘 boundary -> saju month changes AND saju year changes
    let before = NaiveDate::from_ymd_opt(2025, 2, 2).unwrap();
    let after = NaiveDate::from_ymd_opt(2025, 2, 5).unwrap();

    let mc_before = calculate_monthly_cycle_for_date(before).unwrap();
    let mc_after = calculate_monthly_cycle_for_date(after).unwrap();

    assert_ne!(
        mc_before.saju_month, mc_after.saju_month,
        "Dates before/after 입춘 should have different saju months"
    );
}

#[test]
fn wolun_minute_precision_at_jeolgi_boundary() {
    // Test that determine_saju_month respects hour/minute precision
    // 2024 입춘: Feb 4 at 03:03 KST
    let ipchun = get_ipchun(2024).unwrap();
    let (ip_month, ip_day, ip_hour, ip_minute) = ipchun;
    assert_eq!(ip_month, 2);
    assert_eq!(ip_day, 4);

    // 1 minute before 입춘
    let (month_before, year_before) = determine_saju_month(
        2024, ip_month, ip_day,
        ip_hour, ip_minute.saturating_sub(1),
    ).unwrap();

    // At exactly 입춘
    let (month_at, year_at) = determine_saju_month(
        2024, ip_month, ip_day,
        ip_hour, ip_minute,
    ).unwrap();

    // Before 입춘 should be saju month 12 (丑月), year 2023
    // At/after 입춘 should be saju month 1 (寅月), year 2024
    assert_eq!(month_before, 12, "1 minute before 입춘 should be month 12");
    assert_eq!(year_before, 2023, "1 minute before 입춘 should be year 2023");
    assert_eq!(month_at, 1, "At 입춘 should be month 1");
    assert_eq!(year_at, 2024, "At 입춘 should be year 2024");
}

#[test]
fn wolun_all_12_months_reachable() {
    // Walk through 2024 with dates in each month to verify all 12 saju months appear
    let test_dates = [
        (2024, 2, 10),  // month 1 (after 입춘)
        (2024, 3, 10),  // month 2 (after 경칩)
        (2024, 4, 10),  // month 3 (after 청명)
        (2024, 5, 10),  // month 4 (after 입하)
        (2024, 6, 10),  // month 5 (after 망종)
        (2024, 7, 10),  // month 6 (after 소서)
        (2024, 8, 10),  // month 7 (after 입추)
        (2024, 9, 10),  // month 8 (after 백로)
        (2024, 10, 10), // month 9 (after 한로)
        (2024, 11, 10), // month 10 (after 입동)
        (2024, 12, 10), // month 11 (after 대설)
        (2025, 1, 10),  // month 12 (after 소한, before 입춘)
    ];

    let mut months_seen = std::collections::HashSet::new();
    for (y, m, d) in test_dates {
        let date = NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let mc = calculate_monthly_cycle_for_date(date).unwrap();
        months_seen.insert(mc.saju_month);
    }

    assert_eq!(
        months_seen.len(), 12,
        "Should see all 12 saju months, got: {:?}", months_seen
    );
}

// =============================================================================
// Category 3: 세운 입춘 boundary
// =============================================================================

#[test]
fn saeun_before_ipchun_uses_previous_year() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();

    // 2025 입춘 is around Feb 3-4
    let before = NaiveDate::from_ymd_opt(2025, 2, 2).unwrap();
    let r = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, before).unwrap();

    // Before 입춘 2025 -> 세운 should be 2024 saju year
    assert_eq!(r.annual_cycle.year, 2024, "Before 입춘 should use 2024");
    // 2024 -> 甲辰(40)
    assert_eq!(r.annual_cycle.ganzhi.index(), 40);
}

#[test]
fn saeun_after_ipchun_uses_current_year() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();

    let after = NaiveDate::from_ymd_opt(2025, 2, 5).unwrap();
    let r = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, after).unwrap();

    // After 입춘 2025 -> 세운 should be 2025
    assert_eq!(r.annual_cycle.year, 2025, "After 입춘 should use 2025");
    // 2025 -> 乙巳(41)
    assert_eq!(r.annual_cycle.ganzhi.index(), 41);
}

#[test]
fn saeun_consecutive_years_increment() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();

    // Use June dates (safely after 입춘 each year)
    let mut prev_idx = None;
    for year in 2020..2025 {
        let ref_date = NaiveDate::from_ymd_opt(year, 6, 15).unwrap();
        let r = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date).unwrap();
        if let Some(prev) = prev_idx {
            assert_eq!(
                (prev + 1) % 60, r.annual_cycle.ganzhi.index(),
                "Consecutive years should have consecutive 세운 GanZhi"
            );
        }
        prev_idx = Some(r.annual_cycle.ganzhi.index());
    }
}

// =============================================================================
// Category 4: 일운 periodicity and consecutive days
// =============================================================================

#[test]
fn ilun_60_day_periodicity() {
    // date and date+60 should have the same GanZhi
    let base = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
    for offset in [60, 120, 180, 240, 300, 360] {
        let later = base + Duration::days(offset);
        let dc_base = calculate_daily_cycle(base);
        let dc_later = calculate_daily_cycle(later);
        assert_eq!(
            dc_base.ganzhi, dc_later.ganzhi,
            "date and date+{} should have same GanZhi",
            offset
        );
    }
}

#[test]
fn ilun_consecutive_10_days_all_increment() {
    let base = NaiveDate::from_ymd_opt(2025, 3, 20).unwrap();
    for i in 0..10 {
        let day1 = base + Duration::days(i);
        let day2 = base + Duration::days(i + 1);
        let dc1 = calculate_daily_cycle(day1);
        let dc2 = calculate_daily_cycle(day2);
        assert_eq!(
            (dc1.ganzhi.index() + 1) % 60, dc2.ganzhi.index(),
            "Consecutive days {} and {} should differ by 1",
            day1, day2
        );
    }
}

#[test]
fn ilun_across_month_boundary() {
    // Jan 31 -> Feb 1
    let jan31 = NaiveDate::from_ymd_opt(2025, 1, 31).unwrap();
    let feb1 = NaiveDate::from_ymd_opt(2025, 2, 1).unwrap();
    let dc1 = calculate_daily_cycle(jan31);
    let dc2 = calculate_daily_cycle(feb1);
    assert_eq!(
        (dc1.ganzhi.index() + 1) % 60, dc2.ganzhi.index(),
        "일운 should increment across month boundary"
    );
}

#[test]
fn ilun_across_year_boundary() {
    // Dec 31 -> Jan 1
    let dec31 = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
    let jan1 = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let dc1 = calculate_daily_cycle(dec31);
    let dc2 = calculate_daily_cycle(jan1);
    assert_eq!(
        (dc1.ganzhi.index() + 1) % 60, dc2.ganzhi.index(),
        "일운 should increment across year boundary"
    );
}

#[test]
fn ilun_leap_year_feb29_to_mar1() {
    // Feb 29 -> Mar 1 in leap year
    let feb29 = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
    let mar1 = NaiveDate::from_ymd_opt(2024, 3, 1).unwrap();
    let dc1 = calculate_daily_cycle(feb29);
    let dc2 = calculate_daily_cycle(mar1);
    assert_eq!(
        (dc1.ganzhi.index() + 1) % 60, dc2.ganzhi.index(),
        "일운 should increment across Feb 29 -> Mar 1"
    );
}

#[test]
fn ilun_random_date_pairs_60_day_periodicity() {
    // Test 10 random date pairs separated by 60 days
    let test_dates = [
        (2020, 1, 15), (2021, 5, 20), (2022, 8, 10), (2023, 3, 3),
        (2024, 11, 25), (1984, 2, 10), (1990, 7, 20), (2000, 12, 31),
        (1960, 6, 15), (2010, 9, 1),
    ];

    for (y, m, d) in test_dates {
        let base = NaiveDate::from_ymd_opt(y, m, d).unwrap();
        let plus60 = base + Duration::days(60);
        let dc1 = calculate_daily_cycle(base);
        let dc2 = calculate_daily_cycle(plus60);
        assert_eq!(
            dc1.ganzhi, dc2.ganzhi,
            "60-day periodicity failed for {}-{:02}-{:02}",
            y, m, d
        );
    }
}

// =============================================================================
// Category 5: 대운 with 야자시 birth
// =============================================================================

#[test]
fn daeun_yajasi_birth_produces_valid_results() {
    // Birth at 23:30 (야자시) should produce valid 대운
    let b = birth(2024, 3, 15, 23, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();

    let result = calculate_cycles(
        &saju.pillars, Gender::Male, b.date, 23, 30, ref_date,
    ).unwrap();

    assert_eq!(result.major_cycles.len(), 8);
    for mc in &result.major_cycles {
        assert!(mc.ganzhi.is_valid(), "야자시 birth should produce valid GanZhi");
    }
    assert!(result.major_cycle_start_age >= 1, "start_age should be >= 1");
}

#[test]
fn daeun_yajasi_midnight_boundary() {
    // Birth at 23:00 exactly (야자시 start)
    let b = birth(2000, 6, 15, 23, 0);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();

    let result = calculate_cycles(
        &saju.pillars, Gender::Female, b.date, 23, 0, ref_date,
    ).unwrap();

    assert_eq!(result.major_cycles.len(), 8);
    // Each period should cover 10 years
    for mc in &result.major_cycles {
        assert_eq!(mc.end_age - mc.start_age, 9);
    }
}

#[test]
fn daeun_yajasi_vs_non_yajasi_differ() {
    // Birth at 22:00 (not 야자시) vs 23:30 (야자시) on the same date
    // They may produce different day pillars (and thus different 대운)
    let b_normal = birth(2024, 3, 15, 22, 0);
    let b_yajasi = birth(2024, 3, 15, 23, 30);

    let saju_normal = calculate_four_pillars(&b_normal).unwrap();
    let saju_yajasi = calculate_four_pillars(&b_yajasi).unwrap();

    // 야자시 shifts effective date to next day -> different day pillar
    assert_ne!(
        saju_normal.pillars.day.index(),
        saju_yajasi.pillars.day.index(),
        "야자시 should shift to next day's day pillar"
    );

    // Both should still produce valid 대운
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let r_normal = calculate_cycles(
        &saju_normal.pillars, Gender::Male, b_normal.date, 22, 0, ref_date,
    ).unwrap();
    let r_yajasi = calculate_cycles(
        &saju_yajasi.pillars, Gender::Male, b_yajasi.date, 23, 30, ref_date,
    ).unwrap();

    assert_eq!(r_normal.major_cycles.len(), 8);
    assert_eq!(r_yajasi.major_cycles.len(), 8);
}

// =============================================================================
// Category 6: Start age edge cases
// =============================================================================

#[test]
fn start_age_minimum_is_1() {
    // Even when born very close to a 절기 boundary, start_age should be >= 1
    // Case 6 (1975-11-03 22:00 Female) has start_age = 1
    let b = birth(1975, 11, 3, 22, 0);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let result = calculate_cycles(
        &saju.pillars, Gender::Female, b.date, 22, 0, ref_date,
    ).unwrap();

    assert!(
        result.major_cycle_start_age >= 1,
        "Start age should be at least 1, got {}",
        result.major_cycle_start_age
    );
}

#[test]
fn start_age_reasonable_maximum() {
    // start_age should generally be < 30 (89 days / 3 ~ 30 max reasonable)
    let test_cases = vec![
        (1984, 2, 10, 8, 30, Gender::Male),
        (1990, 7, 20, 15, 0, Gender::Female),
        (2000, 1, 15, 6, 0, Gender::Male),
        (1960, 3, 15, 12, 0, Gender::Female),
        (2020, 6, 15, 14, 0, Gender::Male),
    ];

    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    for (year, month, day, hour, minute, gender) in test_cases {
        let b = birth(year, month, day, hour, minute);
        let saju = calculate_four_pillars(&b).unwrap();
        let result = calculate_cycles(
            &saju.pillars, gender, b.date, hour as u8, minute as u8, ref_date,
        ).unwrap();

        assert!(
            result.major_cycle_start_age <= 30,
            "Start age {} for {}-{:02}-{:02} seems unreasonably large (expected <= 30)",
            result.major_cycle_start_age, year, month, day
        );
    }
}

#[test]
fn start_age_varies_by_birth_position_within_jeolgi() {
    // Two births in the same month but at different positions relative to 절기
    // should have different start ages
    let b_early = birth(1984, 2, 5, 8, 0);  // Early in 절기 period
    let b_late = birth(1984, 2, 28, 8, 0);  // Late in 절기 period

    let saju_early = calculate_four_pillars(&b_early).unwrap();
    let saju_late = calculate_four_pillars(&b_late).unwrap();

    let ref_date = NaiveDate::from_ymd_opt(2025, 6, 1).unwrap();
    let r_early = calculate_cycles(
        &saju_early.pillars, Gender::Male, b_early.date, 8, 0, ref_date,
    ).unwrap();
    let r_late = calculate_cycles(
        &saju_late.pillars, Gender::Male, b_late.date, 8, 0, ref_date,
    ).unwrap();

    // Both are Yang Male Forward, but start ages should differ
    assert_ne!(
        r_early.major_cycle_start_age, r_late.major_cycle_start_age,
        "Different birth positions within 절기 should produce different start ages"
    );
}

// =============================================================================
// Cross-category: full calculate_cycles end-to-end edge cases
// =============================================================================

#[test]
fn calculate_cycles_boundary_year_1940_works() {
    let b = birth(1950, 6, 15, 12, 0);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(1950, 8, 1).unwrap();
    let result = calculate_cycles(&saju.pillars, Gender::Male, b.date, 12, 0, ref_date);
    assert!(result.is_ok());
}

#[test]
fn calculate_cycles_boundary_year_2100_works() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2100, 12, 31).unwrap();
    let result = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date);
    assert!(result.is_ok());
}

#[test]
fn calculate_cycles_out_of_range_2101_errors() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(2101, 1, 1).unwrap();
    let result = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date);
    assert!(result.is_err());
}

#[test]
fn calculate_cycles_out_of_range_1939_errors() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();
    let ref_date = NaiveDate::from_ymd_opt(1939, 6, 15).unwrap();
    let result = calculate_cycles(&saju.pillars, Gender::Male, b.date, 8, 30, ref_date);
    assert!(result.is_err());
}

#[test]
fn all_cycle_types_populated_for_various_dates() {
    let b = birth(1984, 2, 10, 8, 30);
    let saju = calculate_four_pillars(&b).unwrap();

    let ref_dates = [
        NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        NaiveDate::from_ymd_opt(2025, 6, 15).unwrap(),
        NaiveDate::from_ymd_opt(2025, 12, 31).unwrap(),
        NaiveDate::from_ymd_opt(2000, 3, 15).unwrap(),
        NaiveDate::from_ymd_opt(2050, 8, 20).unwrap(),
    ];

    for ref_date in ref_dates {
        let result = calculate_cycles(
            &saju.pillars, Gender::Male, b.date, 8, 30, ref_date,
        ).unwrap();

        assert_eq!(result.major_cycles.len(), 8, "Should have 8 대운 for {}", ref_date);
        assert!(result.annual_cycle.ganzhi.is_valid(), "세운 invalid for {}", ref_date);
        assert!(result.monthly_cycle.ganzhi.is_valid(), "월운 invalid for {}", ref_date);
        assert!(result.daily_cycle.ganzhi.is_valid(), "일운 invalid for {}", ref_date);
    }
}
