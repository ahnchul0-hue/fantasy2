//! 월주 (Month Pillar) calculation with 年上起月法.
//!
//! The month pillar has two components:
//! 1. **Branch (지지)**: Fixed per saju month (寅=1月, 卯=2月, ..., 丑=12月)
//! 2. **Stem (천간)**: Determined by 年上起月法 (the year stem determines
//!    the first month's stem, then subsequent months increment sequentially)
//!
//! # 年上起月法 (Year-to-Month Stem Rule)
//!
//! | Year Stem       | Month 1 (寅) Stem |
//! |-----------------|-------------------|
//! | 甲(0) or 己(5)  | 丙(2)             |
//! | 乙(1) or 庚(6)  | 戊(4)             |
//! | 丙(2) or 辛(7)  | 庚(6)             |
//! | 丁(3) or 壬(8)  | 壬(8)             |
//! | 戊(4) or 癸(9)  | 甲(0)             |

use crate::calendar::types::{EarthlyBranch, GanZhi, HeavenlyStem};

/// Given the year pillar's heavenly stem, return the stem index for month 1 (寅月).
///
/// The formula is: `(year_stem.index() % 5) * 2 + 2) % 10`
/// which simplifies the 年上起月法 table.
fn month_one_stem_index(year_stem: HeavenlyStem) -> usize {
    match year_stem.index() % 5 {
        0 => 2, // 甲/己 -> 丙
        1 => 4, // 乙/庚 -> 戊
        2 => 6, // 丙/辛 -> 庚
        3 => 8, // 丁/壬 -> 壬
        4 => 0, // 戊/癸 -> 甲
        _ => unreachable!(),
    }
}

/// Calculate the month pillar (월주).
///
/// # Parameters
/// - `year_stem`: The year pillar's heavenly stem (for 年上起月法)
/// - `saju_month`: The saju month (1-12) as determined by 절기 boundaries
///   (1=寅月, 2=卯月, ..., 12=丑月)
///
/// # Panics
/// Panics if `saju_month` is 0 or greater than 12.
pub fn calculate_month_pillar(year_stem: HeavenlyStem, saju_month: u8) -> GanZhi {
    assert!(
        (1..=12).contains(&saju_month),
        "saju_month must be 1-12, got {}",
        saju_month
    );

    let month_one_stem = month_one_stem_index(year_stem);
    let stem_index = (month_one_stem + (saju_month as usize - 1)) % 10;

    // Branch mapping: saju_month 1 -> 寅(index 2), 2 -> 卯(3), ..., 11 -> 子(0), 12 -> 丑(1)
    let branch_index = (saju_month as usize + 1) % 12;

    GanZhi {
        stem: HeavenlyStem::from_index(stem_index),
        branch: EarthlyBranch::from_index(branch_index),
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, HeavenlyStem};

    // --- 年上起月法 table verification ---

    #[test]
    fn year_stem_gap_month1() {
        // 甲年 month 1 -> 丙寅
        let gz = calculate_month_pillar(HeavenlyStem::Gap, 1);
        assert_eq!(gz.stem, HeavenlyStem::Byeong);
        assert_eq!(gz.branch, EarthlyBranch::In);
        assert_eq!(format!("{}", gz), "丙寅");
    }

    #[test]
    fn year_stem_gi_month1() {
        // 己年 month 1 -> 丙寅 (same as 甲年)
        let gz = calculate_month_pillar(HeavenlyStem::Gi, 1);
        assert_eq!(gz.stem, HeavenlyStem::Byeong);
        assert_eq!(gz.branch, EarthlyBranch::In);
    }

    #[test]
    fn year_stem_eul_month1() {
        // 乙年 month 1 -> 戊寅
        let gz = calculate_month_pillar(HeavenlyStem::Eul, 1);
        assert_eq!(gz.stem, HeavenlyStem::Mu);
        assert_eq!(gz.branch, EarthlyBranch::In);
        assert_eq!(format!("{}", gz), "戊寅");
    }

    #[test]
    fn year_stem_gyeong_month1() {
        // 庚年 month 1 -> 戊寅 (same as 乙年)
        let gz = calculate_month_pillar(HeavenlyStem::Gyeong, 1);
        assert_eq!(gz.stem, HeavenlyStem::Mu);
        assert_eq!(gz.branch, EarthlyBranch::In);
    }

    #[test]
    fn year_stem_byeong_month1() {
        // 丙年 month 1 -> 庚寅
        let gz = calculate_month_pillar(HeavenlyStem::Byeong, 1);
        assert_eq!(gz.stem, HeavenlyStem::Gyeong);
        assert_eq!(gz.branch, EarthlyBranch::In);
        assert_eq!(format!("{}", gz), "庚寅");
    }

    #[test]
    fn year_stem_sin_month1() {
        // 辛年 month 1 -> 庚寅 (same as 丙年)
        let gz = calculate_month_pillar(HeavenlyStem::Sin, 1);
        assert_eq!(gz.stem, HeavenlyStem::Gyeong);
        assert_eq!(gz.branch, EarthlyBranch::In);
    }

    #[test]
    fn year_stem_jeong_month1() {
        // 丁年 month 1 -> 壬寅
        let gz = calculate_month_pillar(HeavenlyStem::Jeong, 1);
        assert_eq!(gz.stem, HeavenlyStem::Im);
        assert_eq!(gz.branch, EarthlyBranch::In);
        assert_eq!(format!("{}", gz), "壬寅");
    }

    #[test]
    fn year_stem_im_month1() {
        // 壬年 month 1 -> 壬寅 (same as 丁年)
        let gz = calculate_month_pillar(HeavenlyStem::Im, 1);
        assert_eq!(gz.stem, HeavenlyStem::Im);
        assert_eq!(gz.branch, EarthlyBranch::In);
    }

    #[test]
    fn year_stem_mu_month1() {
        // 戊年 month 1 -> 甲寅
        let gz = calculate_month_pillar(HeavenlyStem::Mu, 1);
        assert_eq!(gz.stem, HeavenlyStem::Gap);
        assert_eq!(gz.branch, EarthlyBranch::In);
        assert_eq!(format!("{}", gz), "甲寅");
    }

    #[test]
    fn year_stem_gye_month1() {
        // 癸年 month 1 -> 甲寅 (same as 戊年)
        let gz = calculate_month_pillar(HeavenlyStem::Gye, 1);
        assert_eq!(gz.stem, HeavenlyStem::Gap);
        assert_eq!(gz.branch, EarthlyBranch::In);
    }

    // --- Sequential month stem advancement ---

    #[test]
    fn year_stem_gap_month2() {
        // 甲年 month 2 -> 丁卯
        let gz = calculate_month_pillar(HeavenlyStem::Gap, 2);
        assert_eq!(gz.stem, HeavenlyStem::Jeong);
        assert_eq!(gz.branch, EarthlyBranch::Myo);
        assert_eq!(format!("{}", gz), "丁卯");
    }

    #[test]
    fn year_stem_gap_month12() {
        // 甲年 month 12 -> stem: (2 + 11) % 10 = 3 = 丁, branch: (12+1)%12 = 1 = 丑
        let gz = calculate_month_pillar(HeavenlyStem::Gap, 12);
        assert_eq!(gz.stem, HeavenlyStem::Jeong);
        assert_eq!(gz.branch, EarthlyBranch::Chuk);
        assert_eq!(format!("{}", gz), "丁丑");
    }

    // --- Branch is always fixed per saju month ---

    #[test]
    fn month_branch_always_correct() {
        // Month 1 -> 寅, month 2 -> 卯, ..., month 11 -> 子, month 12 -> 丑
        let expected_branches = [
            EarthlyBranch::In,   // month 1
            EarthlyBranch::Myo,  // month 2
            EarthlyBranch::Jin,  // month 3
            EarthlyBranch::Sa,   // month 4
            EarthlyBranch::O,    // month 5
            EarthlyBranch::Mi,   // month 6
            EarthlyBranch::Sin,  // month 7
            EarthlyBranch::Yu,   // month 8
            EarthlyBranch::Sul,  // month 9
            EarthlyBranch::Hae,  // month 10
            EarthlyBranch::Ja,   // month 11
            EarthlyBranch::Chuk, // month 12
        ];

        // Verify for every year stem that branches are always the same
        for stem_idx in 0..10 {
            let year_stem = HeavenlyStem::from_index(stem_idx);
            for month in 1..=12u8 {
                let gz = calculate_month_pillar(year_stem, month);
                assert_eq!(
                    gz.branch,
                    expected_branches[(month - 1) as usize],
                    "Year stem {:?}, month {} should have branch {:?}",
                    year_stem,
                    month,
                    expected_branches[(month - 1) as usize],
                );
            }
        }
    }

    #[test]
    fn all_five_year_groups_complete_cycle() {
        // For each year-stem group (甲/己, 乙/庚, 丙/辛, 丁/壬, 戊/癸),
        // verify months 1-12 produce 12 consecutive stems
        for group_start in [0usize, 1, 2, 3, 4] {
            let year_stem = HeavenlyStem::from_index(group_start);
            let month1_stem = calculate_month_pillar(year_stem, 1).stem.index();

            for m in 1..=12u8 {
                let gz = calculate_month_pillar(year_stem, m);
                assert_eq!(
                    gz.stem.index(),
                    (month1_stem + (m as usize - 1)) % 10,
                    "Group {}, month {}: expected stem {}",
                    group_start,
                    m,
                    (month1_stem + (m as usize - 1)) % 10,
                );
            }
        }
    }
}
