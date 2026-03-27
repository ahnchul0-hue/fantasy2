//! 일주 (Day Pillar) calculation with 야자시 handling.
//!
//! The day pillar uses a simple day-counting scheme from a known reference date.
//! The 60 GanZhi cycle advances one per day.
//!
//! # Reference Point
//! - 1900-01-01 (solar) = 庚子日 = GanZhi index 36
//!
//! # 야자시 (子時 after 23:00)
//! If birth hour >= 23 (야자시 / 조자시 관례), the effective date advances
//! to the next day. This affects both the day pillar and the year/month pillars
//! when the date crosses a month or year boundary.

use chrono::NaiveDate;

use crate::calendar::types::GanZhi;

/// Reference: 1900-01-01 (solar) = 甲戌日 = GanZhi index 10.
///
/// Verified via Julian Day Number method: JDN(1900-01-01) = 2415021.
/// GanZhi index = (JDN + 49) % 60 = (2415021 + 49) % 60 = 10.
/// Cross-validated against manseryeok-js and online 만세력 references.
const REFERENCE_GANZHI_INDEX: usize = 10;

/// Calculate the day pillar (일주) for a given effective solar date.
///
/// The 60 GanZhi cycle advances one per day.
/// Formula: `day_ganzhi_index = (days_since_reference + REFERENCE_GANZHI_INDEX) % 60`
///
/// # Parameters
/// - `effective_date`: The solar date to use (already adjusted for 야자시 if needed)
pub fn calculate_day_pillar(effective_date: NaiveDate) -> GanZhi {
    let reference = NaiveDate::from_ymd_opt(1900, 1, 1).unwrap();
    let days_diff = (effective_date - reference).num_days();

    // Handle negative modulo: (days_diff % 60 + 60) % 60
    let index = ((days_diff % 60 + 60) % 60) as usize;
    let ganzhi_index = (index + REFERENCE_GANZHI_INDEX) % 60;

    GanZhi::from_index(ganzhi_index)
}

/// Determine the effective date considering 야자시 (조자시 관례).
///
/// In saju tradition, the period from 23:00-23:59 (야자시) belongs to the
/// 子時 of the **next** day. This function returns the adjusted date.
///
/// - `birth_hour` < 23 -> same date
/// - `birth_hour` >= 23 -> next day
///
/// # Panics
/// Panics if `birth_date.succ_opt()` returns None (only possible for NaiveDate::MAX).
pub fn effective_date_for_yajasi(birth_date: NaiveDate, birth_hour: u8) -> NaiveDate {
    if birth_hour >= 23 {
        birth_date.succ_opt().expect("date overflow in yajasi adjustment")
    } else {
        birth_date
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, HeavenlyStem};

    #[test]
    fn day_pillar_reference_date() {
        // 1900-01-01 = 甲戌 (index 10)
        // Verified via JDN: (2415021 + 49) % 60 = 10
        let date = NaiveDate::from_ymd_opt(1900, 1, 1).unwrap();
        let gz = calculate_day_pillar(date);
        assert_eq!(gz.stem, HeavenlyStem::Gap);
        assert_eq!(gz.branch, EarthlyBranch::Sul);
        assert_eq!(gz.index(), 10);
        assert_eq!(format!("{}", gz), "甲戌");
    }

    #[test]
    fn day_pillar_next_day() {
        // 1900-01-02 = 乙亥 (index 11)
        let date = NaiveDate::from_ymd_opt(1900, 1, 2).unwrap();
        let gz = calculate_day_pillar(date);
        assert_eq!(gz.stem, HeavenlyStem::Eul);
        assert_eq!(gz.branch, EarthlyBranch::Hae);
        assert_eq!(gz.index(), 11);
        assert_eq!(format!("{}", gz), "乙亥");
    }

    #[test]
    fn day_pillar_60_day_cycle() {
        // 1900-01-01 + 60 days = 1900-03-02 should be 甲戌 again (index 10)
        let date = NaiveDate::from_ymd_opt(1900, 3, 2).unwrap();
        let gz = calculate_day_pillar(date);
        assert_eq!(gz.index(), 10);
        assert_eq!(format!("{}", gz), "甲戌");
    }

    #[test]
    fn day_pillar_120_day_cycle() {
        // 1900-01-01 + 120 days = 1900-05-01 should be 甲戌 again
        let date = NaiveDate::from_ymd_opt(1900, 5, 1).unwrap();
        let gz = calculate_day_pillar(date);
        assert_eq!(gz.index(), 10);
    }

    #[test]
    fn day_pillar_consecutive_days_advance() {
        // 10 consecutive days should show sequential GanZhi indices
        let base = NaiveDate::from_ymd_opt(1900, 1, 1).unwrap();
        for i in 0..10 {
            let date = base + chrono::Duration::days(i);
            let gz = calculate_day_pillar(date);
            assert_eq!(gz.index(), (10 + i as usize) % 60);
        }
    }

    #[test]
    fn day_pillar_modern_date_2024_01_01() {
        // 2024-01-01: days from 1900-01-01 = 45290 days
        // (45290 % 60 + 10) % 60 = (50 + 10) % 60 = 0
        // index 0 = 甲子 (cross-validated with manseryeok-js)
        let date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let gz = calculate_day_pillar(date);
        let days = (date - NaiveDate::from_ymd_opt(1900, 1, 1).unwrap()).num_days();
        assert_eq!(days, 45290);
        let expected_idx = ((45290 % 60) as usize + 10) % 60;
        assert_eq!(expected_idx, 0);
        assert_eq!(gz.index(), 0);
        assert_eq!(format!("{}", gz), "甲子");
    }

    #[test]
    fn day_pillar_before_reference() {
        // 1899-12-31 = 1 day before reference. Should be index 9 = 癸酉
        let date = NaiveDate::from_ymd_opt(1899, 12, 31).unwrap();
        let gz = calculate_day_pillar(date);
        assert_eq!(gz.index(), 9);
        assert_eq!(gz.stem, HeavenlyStem::Gye);
        assert_eq!(gz.branch, EarthlyBranch::Yu);
    }

    // --- 야자시 tests ---

    #[test]
    fn yajasi_before_23() {
        let date = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap();
        let effective = effective_date_for_yajasi(date, 22);
        assert_eq!(effective, NaiveDate::from_ymd_opt(2024, 3, 15).unwrap());
    }

    #[test]
    fn yajasi_at_23() {
        let date = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap();
        let effective = effective_date_for_yajasi(date, 23);
        assert_eq!(effective, NaiveDate::from_ymd_opt(2024, 3, 16).unwrap());
    }

    #[test]
    fn yajasi_year_boundary() {
        // 2024-12-31 23:xx -> effective date 2025-01-01
        let date = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
        let effective = effective_date_for_yajasi(date, 23);
        assert_eq!(effective, NaiveDate::from_ymd_opt(2025, 1, 1).unwrap());
    }

    #[test]
    fn yajasi_at_hour_0() {
        // Hour 0 is NOT 야자시 (it's already the next day)
        let date = NaiveDate::from_ymd_opt(2024, 3, 16).unwrap();
        let effective = effective_date_for_yajasi(date, 0);
        assert_eq!(effective, NaiveDate::from_ymd_opt(2024, 3, 16).unwrap());
    }

    #[test]
    fn yajasi_affects_day_pillar() {
        // 2024-03-15 22:00 -> day pillar for 2024-03-15
        // 2024-03-15 23:00 -> day pillar for 2024-03-16 (one index later)
        let base = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap();

        let eff_before = effective_date_for_yajasi(base, 22);
        let eff_after = effective_date_for_yajasi(base, 23);

        let gz_before = calculate_day_pillar(eff_before);
        let gz_after = calculate_day_pillar(eff_after);

        assert_eq!((gz_before.index() + 1) % 60, gz_after.index());
    }

    #[test]
    fn yajasi_month_boundary() {
        // 2024-02-29 23:xx -> effective date 2024-03-01 (leap year)
        let date = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
        let effective = effective_date_for_yajasi(date, 23);
        assert_eq!(effective, NaiveDate::from_ymd_opt(2024, 3, 1).unwrap());
    }
}
