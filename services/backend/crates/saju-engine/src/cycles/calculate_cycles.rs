//! Unified cycle calculation API (D-04 decision).
//!
//! `calculate_cycles()` is the single entry point for all fortune cycle
//! calculations. It computes 대운, 세운, 월운, and 일운 from the user's
//! four pillars, gender, birth data, and a reference date.
//!
//! Phase 5 (AI Integration) injects cycle context into prompts.
//! Phase 8 (daily/monthly fortune) uses 세운+월운+일운 from this result.

use chrono::{Datelike, NaiveDate};

use crate::calendar::solar_terms::determine_saju_month;
use crate::calendar::types::{FourPillars, SajuError};

use super::annual_cycle::calculate_annual_cycle;
use super::daily_cycle::calculate_daily_cycle;
use super::major_cycle::calculate_major_cycles;
use super::monthly_cycle::calculate_monthly_cycle_for_date;
use super::types::{CycleResult, Gender};

/// Calculate all fortune cycles (대운/세운/월운/일운) in one call.
///
/// # Parameters
/// - `pillars`: The user's four pillars (computed from birth)
/// - `gender`: Male or Female (determines 대운 direction)
/// - `solar_birth_date`: User's solar birth date
/// - `birth_hour`: Birth hour (0-23), used for 대운 start age precision
/// - `birth_minute`: Birth minute (0-59)
/// - `reference_date`: The date to compute 세운/월운/일운 for (e.g., today)
///
/// # Returns
/// `CycleResult` with:
/// - 대운: 8 periods with direction and start age, based on birth data
/// - 세운: the reference year's GanZhi (입춘-adjusted saju year)
/// - 월운: the reference month's GanZhi (절기-adjusted saju month)
/// - 일운: the reference date's GanZhi
///
/// # Design Note (D-04)
/// This is the single entry point for all cycle calculations.
/// Phase 5 (AI) uses this to inject cycle context into prompts.
/// Phase 8 (daily/monthly fortune) uses 세운+월운+일운 from this result.
/// Callers can cache the result since 대운 only changes every ~10 years.
///
/// # Errors
/// - `SajuError::DateOutOfRange` if the reference_date or birth_date year
///   is outside the supported range (1940-2100).
pub fn calculate_cycles(
    pillars: &FourPillars,
    gender: Gender,
    solar_birth_date: NaiveDate,
    birth_hour: u8,
    birth_minute: u8,
    reference_date: NaiveDate,
) -> Result<CycleResult, SajuError> {
    // Validate reference_date range
    let ref_year = reference_date.year();
    if !(1940..=2100).contains(&ref_year) {
        return Err(SajuError::DateOutOfRange { year: ref_year });
    }

    // Step 1: Calculate 대운 (major luck cycles) from birth data
    let (major_cycles, direction, start_age) =
        calculate_major_cycles(pillars, gender, solar_birth_date, birth_hour, birth_minute)?;

    // Step 2: Calculate 세운 (annual luck cycle)
    // Determine the reference date's saju year using 절기-based boundary.
    // Use noon (12:00) as neutral time for saju-year determination.
    let (_saju_month, saju_year) = determine_saju_month(
        ref_year,
        reference_date.month() as u8,
        reference_date.day() as u8,
        12,
        0,
    )?;
    let annual_cycle = calculate_annual_cycle(saju_year);

    // Step 3: Calculate 월운 (monthly luck cycle) for the reference date
    let monthly_cycle = calculate_monthly_cycle_for_date(reference_date)?;

    // Step 4: Calculate 일운 (daily luck cycle) for the reference date
    let daily_cycle = calculate_daily_cycle(reference_date);

    // Step 5: Package into CycleResult
    Ok(CycleResult {
        major_cycles,
        direction,
        major_cycle_start_age: start_age,
        annual_cycle,
        monthly_cycle,
        daily_cycle,
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::solar_terms::determine_saju_month;
    use crate::cycles::types::CycleDirection;
    use crate::pillars::{
        calculate_month_pillar, calculate_year_pillar,
        day_pillar::{calculate_day_pillar, effective_date_for_yajasi},
        hour_pillar::calculate_hour_pillar,
    };

    /// Helper: compute FourPillars for a given date/time
    fn make_pillars(year: i32, month: u32, day: u32, hour: u8, minute: u8) -> FourPillars {
        let birth_date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
        let effective_date = effective_date_for_yajasi(birth_date, hour);
        let (saju_month, _saju_year) = determine_saju_month(
            effective_date.year(),
            effective_date.month() as u8,
            effective_date.day() as u8,
            hour,
            minute,
        )
        .unwrap();
        let year_pillar = calculate_year_pillar(effective_date, hour, minute).unwrap();
        let month_pillar = calculate_month_pillar(year_pillar.stem, saju_month);
        let day_pillar = calculate_day_pillar(effective_date);
        let hour_pillar = calculate_hour_pillar(day_pillar.stem, hour);
        FourPillars {
            year: year_pillar,
            month: month_pillar,
            day: day_pillar,
            hour: Some(hour_pillar),
        }
    }

    // =========================================================================
    // 1. Full pipeline tests (calculate_four_pillars -> calculate_cycles)
    // =========================================================================

    #[test]
    fn full_pipeline_1984_02_10_male() {
        // Birth 1984-02-10 08:30 Male, reference 2025-03-26
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();
        let ref_date = NaiveDate::from_ymd_opt(2025, 3, 26).unwrap();

        let result = calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref_date).unwrap();

        // 대운: 8 entries, Forward direction (甲 = Yang + Male)
        assert_eq!(result.major_cycles.len(), 8);
        assert_eq!(result.direction, CycleDirection::Forward);
        // First 대운 should be 丁卯(3) from month pillar 丙寅(2)
        assert_eq!(result.major_cycles[0].ganzhi.index(), 3);
        assert_eq!(format!("{}", result.major_cycles[0].ganzhi), "\u{4e01}\u{536f}"); // 丁卯

        // 세운: 2025 after 입춘 -> saju year 2025 -> 乙巳(41)
        assert_eq!(result.annual_cycle.ganzhi.index(), 41);
        assert_eq!(format!("{}", result.annual_cycle.ganzhi), "\u{4e59}\u{5df3}"); // 乙巳

        // 월운: 2025-03-26 is after 경칩 -> saju month 2
        assert_eq!(result.monthly_cycle.saju_month, 2);

        // 일운: should have a valid GanZhi for 2025-03-26
        assert!(result.daily_cycle.ganzhi.is_valid());
        assert_eq!(result.daily_cycle.date, ref_date);
    }

    #[test]
    fn full_pipeline_1990_07_20_female() {
        // Birth 1990-07-20 15:00 Female, reference 2025-03-26
        // 庚午年, 庚 = Yang + Female = Reverse
        let pillars = make_pillars(1990, 7, 20, 15, 0);
        let birth_date = NaiveDate::from_ymd_opt(1990, 7, 20).unwrap();
        let ref_date = NaiveDate::from_ymd_opt(2025, 3, 26).unwrap();

        let result =
            calculate_cycles(&pillars, Gender::Female, birth_date, 15, 0, ref_date).unwrap();

        assert_eq!(result.major_cycles.len(), 8);
        assert_eq!(result.direction, CycleDirection::Reverse);

        // All four cycles populated
        assert!(result.annual_cycle.ganzhi.is_valid());
        assert!(result.monthly_cycle.ganzhi.is_valid());
        assert!(result.daily_cycle.ganzhi.is_valid());
    }

    // =========================================================================
    // 2. Reference date variation tests (입춘 boundary)
    // =========================================================================

    #[test]
    fn reference_before_ipchun_uses_previous_saju_year() {
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();

        // Reference 2025-01-15 (before 입춘) -> 세운 uses 2024 saju year
        let ref_before = NaiveDate::from_ymd_opt(2025, 1, 15).unwrap();
        let result_before =
            calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref_before).unwrap();
        // 2024 -> 甲辰(40)
        assert_eq!(result_before.annual_cycle.ganzhi.index(), 40);
        assert_eq!(result_before.annual_cycle.year, 2024);
    }

    #[test]
    fn reference_after_ipchun_uses_current_saju_year() {
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();

        // Reference 2025-03-15 (after 입춘) -> 세운 uses 2025 saju year
        let ref_after = NaiveDate::from_ymd_opt(2025, 3, 15).unwrap();
        let result_after =
            calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref_after).unwrap();
        // 2025 -> 乙巳(41)
        assert_eq!(result_after.annual_cycle.ganzhi.index(), 41);
        assert_eq!(result_after.annual_cycle.year, 2025);
    }

    #[test]
    fn different_reference_dates_different_monthly_cycles() {
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();

        let ref_march = NaiveDate::from_ymd_opt(2025, 3, 15).unwrap();
        let ref_june = NaiveDate::from_ymd_opt(2025, 6, 15).unwrap();

        let result_march =
            calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref_march).unwrap();
        let result_june =
            calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref_june).unwrap();

        // Different months -> different 월운
        assert_ne!(
            result_march.monthly_cycle.ganzhi,
            result_june.monthly_cycle.ganzhi
        );
    }

    // =========================================================================
    // 3. Consecutive day test (일운)
    // =========================================================================

    #[test]
    fn consecutive_days_daily_cycle_increments_by_one() {
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();

        let ref1 = NaiveDate::from_ymd_opt(2025, 3, 26).unwrap();
        let ref2 = NaiveDate::from_ymd_opt(2025, 3, 27).unwrap();

        let r1 = calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref1).unwrap();
        let r2 = calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref2).unwrap();

        assert_eq!(
            (r1.daily_cycle.ganzhi.index() + 1) % 60,
            r2.daily_cycle.ganzhi.index()
        );
    }

    // =========================================================================
    // 4. 절기 boundary month test
    // =========================================================================

    #[test]
    fn jeolgi_boundary_changes_monthly_cycle() {
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();

        // 2025 경칩 is approximately Mar 5-6
        let before_gyeongchip = NaiveDate::from_ymd_opt(2025, 3, 4).unwrap();
        let after_gyeongchip = NaiveDate::from_ymd_opt(2025, 3, 7).unwrap();

        let r_before =
            calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, before_gyeongchip)
                .unwrap();
        let r_after =
            calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, after_gyeongchip).unwrap();

        assert_ne!(
            r_before.monthly_cycle.saju_month,
            r_after.monthly_cycle.saju_month
        );
    }

    // =========================================================================
    // 5. Error case: out-of-range reference date
    // =========================================================================

    #[test]
    fn error_reference_date_year_2101() {
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();
        let ref_date = NaiveDate::from_ymd_opt(2101, 1, 1).unwrap();

        let result = calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref_date);
        assert!(result.is_err());
        match result.unwrap_err() {
            SajuError::DateOutOfRange { year } => assert_eq!(year, 2101),
            other => panic!("Expected DateOutOfRange, got: {:?}", other),
        }
    }

    #[test]
    fn error_reference_date_year_1939() {
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();
        let ref_date = NaiveDate::from_ymd_opt(1939, 6, 15).unwrap();

        let result = calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref_date);
        assert!(result.is_err());
        match result.unwrap_err() {
            SajuError::DateOutOfRange { year } => assert_eq!(year, 1939),
            other => panic!("Expected DateOutOfRange, got: {:?}", other),
        }
    }

    // =========================================================================
    // 6. Serialization round-trip test
    // =========================================================================

    #[test]
    fn cycle_result_serializes_and_deserializes() {
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();
        let ref_date = NaiveDate::from_ymd_opt(2025, 3, 26).unwrap();

        let result = calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref_date).unwrap();

        let json = serde_json::to_string(&result).expect("serialize failed");
        let deserialized: CycleResult =
            serde_json::from_str(&json).expect("deserialize failed");

        assert_eq!(result.major_cycles.len(), deserialized.major_cycles.len());
        assert_eq!(result.direction, deserialized.direction);
        assert_eq!(result.major_cycle_start_age, deserialized.major_cycle_start_age);
        assert_eq!(result.annual_cycle.ganzhi, deserialized.annual_cycle.ganzhi);
        assert_eq!(result.monthly_cycle.ganzhi, deserialized.monthly_cycle.ganzhi);
        assert_eq!(result.daily_cycle.ganzhi, deserialized.daily_cycle.ganzhi);
    }

    // =========================================================================
    // 7. Major cycles data integrity
    // =========================================================================

    #[test]
    fn major_cycles_has_8_entries() {
        let pillars = make_pillars(2000, 6, 15, 14, 0);
        let birth_date = NaiveDate::from_ymd_opt(2000, 6, 15).unwrap();
        let ref_date = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();

        let result =
            calculate_cycles(&pillars, Gender::Male, birth_date, 14, 0, ref_date).unwrap();
        assert_eq!(result.major_cycles.len(), 8);
    }

    #[test]
    fn all_ganzhi_in_result_are_valid() {
        let cases = vec![
            (1984, 2, 10, 8, 30, Gender::Male),
            (1990, 7, 20, 15, 0, Gender::Female),
            (2000, 6, 15, 14, 0, Gender::Male),
            (1960, 3, 15, 12, 0, Gender::Female),
        ];

        let ref_date = NaiveDate::from_ymd_opt(2025, 3, 26).unwrap();

        for (y, m, d, h, min, g) in cases {
            let pillars = make_pillars(y, m, d, h, min);
            let birth_date = NaiveDate::from_ymd_opt(y, m as u32, d as u32).unwrap();
            let result = calculate_cycles(&pillars, g, birth_date, h, min, ref_date).unwrap();

            for mc in &result.major_cycles {
                assert!(mc.ganzhi.is_valid(), "Invalid 대운 GanZhi for {}-{}-{}", y, m, d);
            }
            assert!(result.annual_cycle.ganzhi.is_valid());
            assert!(result.monthly_cycle.ganzhi.is_valid());
            assert!(result.daily_cycle.ganzhi.is_valid());
        }
    }

    // =========================================================================
    // 8. Same birth, same day => same 대운 but 일운 changes
    // =========================================================================

    #[test]
    fn same_birth_different_ref_dates_same_major_cycles() {
        let pillars = make_pillars(1984, 2, 10, 8, 30);
        let birth_date = NaiveDate::from_ymd_opt(1984, 2, 10).unwrap();

        let ref1 = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
        let ref2 = NaiveDate::from_ymd_opt(2025, 6, 15).unwrap();

        let r1 = calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref1).unwrap();
        let r2 = calculate_cycles(&pillars, Gender::Male, birth_date, 8, 30, ref2).unwrap();

        // 대운 should be identical (depends only on birth data)
        assert_eq!(r1.major_cycles.len(), r2.major_cycles.len());
        for (mc1, mc2) in r1.major_cycles.iter().zip(r2.major_cycles.iter()) {
            assert_eq!(mc1.ganzhi, mc2.ganzhi);
            assert_eq!(mc1.start_age, mc2.start_age);
        }
        assert_eq!(r1.direction, r2.direction);
        assert_eq!(r1.major_cycle_start_age, r2.major_cycle_start_age);

        // But 일운 should differ
        assert_ne!(r1.daily_cycle.ganzhi, r2.daily_cycle.ganzhi);
    }
}
