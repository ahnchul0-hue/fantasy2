//! 일운 (Daily Luck Cycle) calculation.
//!
//! The 일운 uses the same algorithm as the day pillar: the 60-GanZhi cycle
//! rotates once per day. Every day has a fixed GanZhi regardless of whose
//! fortune is being read.
//!
//! Note: 일운 does NOT apply 야자시 adjustment. 야자시 is only for the
//! birth chart's day pillar. For fortune reading purposes (오늘의 운세),
//! the day's GanZhi follows the calendar date.

use chrono::NaiveDate;

use crate::pillars::day_pillar::calculate_day_pillar;

use super::types::DailyCycle;

/// Calculate 일운 (daily luck cycle) for a specific date.
///
/// Uses the same algorithm as the day pillar: the 60-GanZhi cycle
/// rotates once per day. Every day has a fixed GanZhi regardless of
/// whose fortune is being read.
///
/// # Parameters
/// - `date`: The solar calendar date
pub fn calculate_daily_cycle(date: NaiveDate) -> DailyCycle {
    DailyCycle {
        ganzhi: calculate_day_pillar(date),
        date,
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
    fn daily_2024_01_01_gap_ja() {
        // 2024-01-01 -> GanZhi index 0 = 甲子 (cross-validated in Phase 3)
        let dc = calculate_daily_cycle(NaiveDate::from_ymd_opt(2024, 1, 1).unwrap());
        assert_eq!(dc.ganzhi.index(), 0);
        assert_eq!(dc.ganzhi.stem, HeavenlyStem::Gap);
        assert_eq!(dc.ganzhi.branch, EarthlyBranch::Ja);
        assert_eq!(format!("{}", dc.ganzhi), "甲子");
        assert_eq!(dc.date, NaiveDate::from_ymd_opt(2024, 1, 1).unwrap());
    }

    #[test]
    fn daily_2024_02_10_gap_jin() {
        // 2024-02-10 -> GanZhi index 40 = 甲辰 (cross-validated in Phase 3)
        let dc = calculate_daily_cycle(NaiveDate::from_ymd_opt(2024, 2, 10).unwrap());
        assert_eq!(dc.ganzhi.index(), 40);
        assert_eq!(format!("{}", dc.ganzhi), "甲辰");
    }

    #[test]
    fn daily_consecutive_dates_increment() {
        // Consecutive dates should have consecutive GanZhi indices (mod 60)
        let base = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        for i in 0..60 {
            let date = base + chrono::Duration::days(i);
            let dc = calculate_daily_cycle(date);
            assert_eq!(
                dc.ganzhi.index(),
                (i as usize) % 60,
                "Date {} should have index {}",
                date,
                (i as usize) % 60
            );
        }
    }

    #[test]
    fn daily_60_day_periodicity() {
        // date and date+60 should have the same GanZhi
        let base = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let offset = base + chrono::Duration::days(60);
        let dc1 = calculate_daily_cycle(base);
        let dc2 = calculate_daily_cycle(offset);
        assert_eq!(dc1.ganzhi, dc2.ganzhi);
    }

    #[test]
    fn daily_120_day_periodicity() {
        // 120 days = 2 full cycles
        let base = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap();
        let offset = base + chrono::Duration::days(120);
        let dc1 = calculate_daily_cycle(base);
        let dc2 = calculate_daily_cycle(offset);
        assert_eq!(dc1.ganzhi, dc2.ganzhi);
    }

    #[test]
    fn daily_date_is_preserved() {
        let date = NaiveDate::from_ymd_opt(2000, 6, 15).unwrap();
        let dc = calculate_daily_cycle(date);
        assert_eq!(dc.date, date);
    }

    #[test]
    fn daily_all_ganzhi_are_valid() {
        // Check 60 consecutive days all produce valid GanZhi
        let base = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        for i in 0..60 {
            let date = base + chrono::Duration::days(i);
            let dc = calculate_daily_cycle(date);
            assert!(dc.ganzhi.is_valid(), "Invalid GanZhi for date {}", date);
        }
    }

    #[test]
    fn daily_historical_date_1984() {
        // 1984-02-05 -> should produce a valid GanZhi
        let dc = calculate_daily_cycle(NaiveDate::from_ymd_opt(1984, 2, 5).unwrap());
        assert!(dc.ganzhi.is_valid());
        // From Phase 3 integration test: 1984-02-05 day index = 5 (己巳)
        assert_eq!(dc.ganzhi.index(), 5);
        assert_eq!(dc.ganzhi.stem, HeavenlyStem::Gi);
        assert_eq!(dc.ganzhi.branch, EarthlyBranch::Sa);
    }
}
