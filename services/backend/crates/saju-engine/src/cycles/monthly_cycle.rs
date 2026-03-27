//! 월운 (Monthly Luck Cycle) calculation.
//!
//! The 월운 uses the same 年上起月法 formula as the month pillar:
//! the year stem determines the starting stem for month 1, then
//! subsequent months increment sequentially.
//!
//! Two public functions:
//! - `calculate_monthly_cycle_from_parts()` - low-level, from known year stem + saju month
//! - `calculate_monthly_cycle_for_date()` - high-level, determines saju month from 절기

use chrono::NaiveDate;

use crate::calendar::solar_terms::determine_saju_month;
use crate::calendar::types::{GanZhi, HeavenlyStem, SajuError};
use crate::pillars::month_pillar::calculate_month_pillar;

use super::types::MonthlyCycle;

/// Calculate 월운 from already-known year stem and saju month.
///
/// This is the low-level function, using the same 年上起月法 logic
/// as the month pillar calculation.
///
/// # Parameters
/// - `year_stem`: The year's heavenly stem (for 年上起月法)
/// - `saju_month`: The saju month (1-12, 1=寅月 through 12=丑月)
/// - `year`: Calendar year for the result metadata
pub fn calculate_monthly_cycle_from_parts(
    year_stem: HeavenlyStem,
    saju_month: u8,
    year: i32,
) -> MonthlyCycle {
    let ganzhi = calculate_month_pillar(year_stem, saju_month);
    MonthlyCycle {
        ganzhi,
        year,
        saju_month,
    }
}

/// Calculate 월운 for a specific solar date.
///
/// Determines the saju month from 절기 boundaries, then applies 年上起月法
/// to compute the month's GanZhi.
///
/// # Parameters
/// - `solar_date`: The target solar date
///
/// # Errors
/// Returns `SajuError::DateOutOfRange` if the date's year is outside the
/// supported range (1940-2100).
pub fn calculate_monthly_cycle_for_date(solar_date: NaiveDate) -> Result<MonthlyCycle, SajuError> {
    use chrono::Datelike;

    let solar_year = solar_date.year();
    let solar_month = solar_date.month() as u8;
    let solar_day = solar_date.day() as u8;

    // Use noon as default time for 절기 determination (avoids edge cases)
    let (saju_month, saju_year) = determine_saju_month(solar_year, solar_month, solar_day, 12, 0)?;

    // Get year stem from saju_year
    let year_ganzhi_index = ((saju_year - 4) % 60 + 60) as usize % 60;
    let year_ganzhi = GanZhi::from_index(year_ganzhi_index);
    let year_stem = year_ganzhi.stem;

    let ganzhi = calculate_month_pillar(year_stem, saju_month);
    Ok(MonthlyCycle {
        ganzhi,
        year: solar_year,
        saju_month,
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, HeavenlyStem};

    // --- 年上起月法 verification via calculate_monthly_cycle_from_parts ---

    #[test]
    fn monthly_gap_month1_byeong_in() {
        // Year stem 甲 + month 1 -> 丙寅
        let mc = calculate_monthly_cycle_from_parts(HeavenlyStem::Gap, 1, 2024);
        assert_eq!(mc.ganzhi.stem, HeavenlyStem::Byeong);
        assert_eq!(mc.ganzhi.branch, EarthlyBranch::In);
        assert_eq!(format!("{}", mc.ganzhi), "丙寅");
        assert_eq!(mc.saju_month, 1);
    }

    #[test]
    fn monthly_gyeong_month5_im_o() {
        // Year stem 庚 + month 5 -> 壬午
        // 庚 index=6, month_one_stem = (6%5)*2+2 = 4 = 戊
        // month 5 stem = (4 + 4)%10 = 8 = 壬
        // month 5 branch = (5+1)%12 = 6 = 午
        let mc = calculate_monthly_cycle_from_parts(HeavenlyStem::Gyeong, 5, 2000);
        assert_eq!(mc.ganzhi.stem, HeavenlyStem::Im);
        assert_eq!(mc.ganzhi.branch, EarthlyBranch::O);
        assert_eq!(format!("{}", mc.ganzhi), "壬午");
    }

    #[test]
    fn monthly_eul_month3_gyeong_jin() {
        // Year stem 乙 + month 3 -> stem (4+2)%10=6=庚, branch (3+1)%12=4=辰
        let mc = calculate_monthly_cycle_from_parts(HeavenlyStem::Eul, 3, 2025);
        assert_eq!(mc.ganzhi.stem, HeavenlyStem::Gyeong);
        assert_eq!(mc.ganzhi.branch, EarthlyBranch::Jin);
        assert_eq!(format!("{}", mc.ganzhi), "庚辰");
    }

    #[test]
    fn monthly_gi_month12_jeong_chuk() {
        // Year stem 己 + month 12 -> stem (2+11)%10=3=丁, branch (12+1)%12=1=丑
        let mc = calculate_monthly_cycle_from_parts(HeavenlyStem::Gi, 12, 2024);
        assert_eq!(mc.ganzhi.stem, HeavenlyStem::Jeong);
        assert_eq!(mc.ganzhi.branch, EarthlyBranch::Chuk);
        assert_eq!(format!("{}", mc.ganzhi), "丁丑");
    }

    #[test]
    fn monthly_all_year_stems_month1() {
        // Verify month 1 stem for all 10 year stems
        let expected_month1_stems = [
            HeavenlyStem::Byeong, // 甲 -> 丙
            HeavenlyStem::Mu,     // 乙 -> 戊
            HeavenlyStem::Gyeong, // 丙 -> 庚
            HeavenlyStem::Im,     // 丁 -> 壬
            HeavenlyStem::Gap,    // 戊 -> 甲
            HeavenlyStem::Byeong, // 己 -> 丙
            HeavenlyStem::Mu,     // 庚 -> 戊
            HeavenlyStem::Gyeong, // 辛 -> 庚
            HeavenlyStem::Im,     // 壬 -> 壬
            HeavenlyStem::Gap,    // 癸 -> 甲
        ];

        for (idx, expected_stem) in expected_month1_stems.iter().enumerate() {
            let year_stem = HeavenlyStem::from_index(idx);
            let mc = calculate_monthly_cycle_from_parts(year_stem, 1, 2024);
            assert_eq!(
                mc.ganzhi.stem, *expected_stem,
                "Year stem {:?} month 1: expected {:?}, got {:?}",
                year_stem, expected_stem, mc.ganzhi.stem
            );
        }
    }

    // --- calculate_monthly_cycle_for_date tests ---

    #[test]
    fn monthly_for_date_2024_06_15() {
        // 2024-06-15 should be after 망종 (~Jun 6) -> saju month 5 (午月)
        // Year: 2024 (after 입춘) -> stem 甲
        // Month 5 with stem 甲: stem = (2+4)%10 = 6 = 庚, branch = 6 = 午
        let date = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        let mc = calculate_monthly_cycle_for_date(date).unwrap();

        assert_eq!(mc.saju_month, 5);
        assert_eq!(mc.ganzhi.stem, HeavenlyStem::Gyeong);
        assert_eq!(mc.ganzhi.branch, EarthlyBranch::O);
        assert_eq!(format!("{}", mc.ganzhi), "庚午");
    }

    #[test]
    fn monthly_for_date_2024_02_10() {
        // 2024-02-10 after 입춘 -> saju month 1, year stem 甲 -> 丙寅
        let date = NaiveDate::from_ymd_opt(2024, 2, 10).unwrap();
        let mc = calculate_monthly_cycle_for_date(date).unwrap();

        assert_eq!(mc.saju_month, 1);
        assert_eq!(format!("{}", mc.ganzhi), "丙寅");
    }

    #[test]
    fn monthly_for_date_boundary_around_jeolgi() {
        // 2024-03-05 should be before 경칩 (~Mar 5-6) -> saju month 1
        // 2024-03-07 should be after 경칩 -> saju month 2
        let date_before = NaiveDate::from_ymd_opt(2024, 3, 4).unwrap();
        let date_after = NaiveDate::from_ymd_opt(2024, 3, 7).unwrap();

        let mc_before = calculate_monthly_cycle_for_date(date_before).unwrap();
        let mc_after = calculate_monthly_cycle_for_date(date_after).unwrap();

        // They should have different saju months
        assert_ne!(
            mc_before.saju_month, mc_after.saju_month,
            "Expected different saju months around 경칩 boundary"
        );
    }

    #[test]
    fn monthly_for_date_january_before_ipchun() {
        // 2024-01-15 is before 입춘 -> saju year 2023, stem 癸
        // Should be in saju month 12 (丑月) -> stem (0+11)%10=1=乙
        // Actually, 소한 is ~Jan 6, so Jan 15 is after 소한 -> month 12
        let date = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        let mc = calculate_monthly_cycle_for_date(date).unwrap();

        assert_eq!(mc.saju_month, 12);
        // Year stem for saju year 2023: (2023-4)%60 = 39 -> stem 39%10=9 = 癸
        // Month 12 stem: 癸 -> month_one_stem = (9%5)*2+2 = 10%10=0 = 甲
        // month 12 stem = (0+11)%10 = 1 = 乙
        assert_eq!(mc.ganzhi.stem, HeavenlyStem::Eul);
        assert_eq!(mc.ganzhi.branch, EarthlyBranch::Chuk);
    }

    #[test]
    fn monthly_result_has_correct_year() {
        let date = NaiveDate::from_ymd_opt(2024, 6, 15).unwrap();
        let mc = calculate_monthly_cycle_for_date(date).unwrap();
        assert_eq!(mc.year, 2024);
    }
}
