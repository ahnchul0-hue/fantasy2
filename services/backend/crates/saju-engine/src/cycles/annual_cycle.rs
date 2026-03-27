//! 세운 (Annual Luck Cycle) calculation.
//!
//! The 세운 represents the universal energy of a given year.
//! Formula: `ganzhi_index = (year - 4) % 60`
//!
//! This is the same formula as the year pillar, but without 입춘 boundary
//! adjustment. The caller decides whether to pass a calendar year or
//! saju-adjusted year based on context.

use crate::calendar::types::GanZhi;

use super::types::AnnualCycle;

/// Calculate 세운 (annual luck cycle) for a given year.
///
/// The GanZhi for any year follows: `index = (year - 4) % 60`
///
/// In traditional practice, 세운 transitions at 입춘 (same as year pillar),
/// so the caller should pass the saju-adjusted year for fortune readings.
pub fn calculate_annual_cycle(year: i32) -> AnnualCycle {
    let idx = ((year - 4) % 60 + 60) as usize % 60;
    AnnualCycle {
        ganzhi: GanZhi::from_index(idx),
        year,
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
    fn annual_2024_gap_jin() {
        // 2024 -> (2024-4)%60 = 2020%60 = 40 -> 甲辰
        let ac = calculate_annual_cycle(2024);
        assert_eq!(ac.ganzhi.index(), 40);
        assert_eq!(ac.ganzhi.stem, HeavenlyStem::Gap);
        assert_eq!(ac.ganzhi.branch, EarthlyBranch::Jin);
        assert_eq!(format!("{}", ac.ganzhi), "甲辰");
        assert_eq!(ac.year, 2024);
    }

    #[test]
    fn annual_2025_eul_sa() {
        // 2025 -> (2025-4)%60 = 2021%60 = 41 -> 乙巳
        let ac = calculate_annual_cycle(2025);
        assert_eq!(ac.ganzhi.index(), 41);
        assert_eq!(ac.ganzhi.stem, HeavenlyStem::Eul);
        assert_eq!(ac.ganzhi.branch, EarthlyBranch::Sa);
        assert_eq!(format!("{}", ac.ganzhi), "乙巳");
    }

    #[test]
    fn annual_1984_gap_ja() {
        // 1984 -> (1984-4)%60 = 1980%60 = 0 -> 甲子
        let ac = calculate_annual_cycle(1984);
        assert_eq!(ac.ganzhi.index(), 0);
        assert_eq!(format!("{}", ac.ganzhi), "甲子");
    }

    #[test]
    fn annual_2000_gyeong_jin() {
        // 2000 -> (2000-4)%60 = 1996%60 = 16 -> 庚辰
        let ac = calculate_annual_cycle(2000);
        assert_eq!(ac.ganzhi.index(), 16);
        assert_eq!(ac.ganzhi.stem, HeavenlyStem::Gyeong);
        assert_eq!(ac.ganzhi.branch, EarthlyBranch::Jin);
    }

    #[test]
    fn annual_1940_gyeong_jin() {
        // 1940 -> (1940-4)%60 = 1936%60 = 16 -> 庚辰
        let ac = calculate_annual_cycle(1940);
        assert_eq!(ac.ganzhi.index(), 16);
    }

    #[test]
    fn annual_1960_gyeong_ja() {
        // 1960 -> (1960-4)%60 = 1956%60 = 36 -> 庚子
        let ac = calculate_annual_cycle(1960);
        assert_eq!(ac.ganzhi.index(), 36);
        assert_eq!(ac.ganzhi.stem, HeavenlyStem::Gyeong);
        assert_eq!(ac.ganzhi.branch, EarthlyBranch::Ja);
    }

    #[test]
    fn annual_60_year_cycle() {
        // 1984 and 2044 should have the same GanZhi (60-year cycle)
        let a1 = calculate_annual_cycle(1984);
        let a2 = calculate_annual_cycle(2044);
        assert_eq!(a1.ganzhi, a2.ganzhi);
    }

    #[test]
    fn annual_consecutive_years_increment() {
        // Consecutive years should have consecutive GanZhi indices
        for y in 2000..2010 {
            let a1 = calculate_annual_cycle(y);
            let a2 = calculate_annual_cycle(y + 1);
            assert_eq!((a1.ganzhi.index() + 1) % 60, a2.ganzhi.index());
        }
    }
}
