//! 시주 (Hour Pillar) calculation with 日上起時法.
//!
//! The hour pillar maps the birth hour to one of 12 시진 (two-hour periods),
//! each associated with an earthly branch. The stem is determined by the
//! 日上起時法 (Day-to-Hour Stem Rule), which uses the day stem to find the
//! starting stem for 子시 and then increments through the 12 periods.
//!
//! # 12 시진 (Two-Hour Periods)
//!
//! | Hours     | Branch | Name |
//! |-----------|--------|------|
//! | 23:00-00:59 | 子(Ja) | 자시 |
//! | 01:00-02:59 | 丑(Chuk) | 축시 |
//! | 03:00-04:59 | 寅(In) | 인시 |
//! | 05:00-06:59 | 卯(Myo) | 묘시 |
//! | 07:00-08:59 | 辰(Jin) | 진시 |
//! | 09:00-10:59 | 巳(Sa) | 사시 |
//! | 11:00-12:59 | 午(O) | 오시 |
//! | 13:00-14:59 | 未(Mi) | 미시 |
//! | 15:00-16:59 | 申(Sin) | 신시 |
//! | 17:00-18:59 | 酉(Yu) | 유시 |
//! | 19:00-20:59 | 戌(Sul) | 술시 |
//! | 21:00-22:59 | 亥(Hae) | 해시 |
//!
//! # 日上起時法 (Day-to-Hour Stem Rule)
//!
//! | Day Stem       | 子시 Stem |
//! |----------------|-----------|
//! | 甲(0) or 己(5)  | 甲(0)     |
//! | 乙(1) or 庚(6)  | 丙(2)     |
//! | 丙(2) or 辛(7)  | 戊(4)     |
//! | 丁(3) or 壬(8)  | 庚(6)     |
//! | 戊(4) or 癸(9)  | 壬(8)     |

use crate::calendar::types::{EarthlyBranch, GanZhi, HeavenlyStem};

/// Convert a birth hour (0-23) to the corresponding earthly branch (시진).
///
/// The 12 시진 map two-hour periods to earthly branches:
/// - 23, 0 -> 子 (index 0)
/// - 1-2 -> 丑 (index 1)
/// - 3-4 -> 寅 (index 2)
/// - ... and so on
/// - 21-22 -> 亥 (index 11)
///
/// # Panics
/// Panics if `hour` > 23.
pub fn hour_to_branch(hour: u8) -> EarthlyBranch {
    let branch_index = match hour {
        23 | 0 => 0,    // 子
        1..=2 => 1,     // 丑
        3..=4 => 2,     // 寅
        5..=6 => 3,     // 卯
        7..=8 => 4,     // 辰
        9..=10 => 5,    // 巳
        11..=12 => 6,   // 午
        13..=14 => 7,   // 未
        15..=16 => 8,   // 申
        17..=18 => 9,   // 酉
        19..=20 => 10,  // 戌
        21..=22 => 11,  // 亥
        _ => panic!("hour must be 0-23, got {}", hour),
    };
    EarthlyBranch::from_index(branch_index)
}

/// Given the day stem, return the stem index for 子시 (midnight period).
///
/// 日上起時法 formula: `(day_stem.index() % 5) * 2`
///
/// | Day Stem % 5 | 子시 Stem Index |
/// |-------------|-----------------|
/// | 0 (甲/己)    | 0 (甲)          |
/// | 1 (乙/庚)    | 2 (丙)          |
/// | 2 (丙/辛)    | 4 (戊)          |
/// | 3 (丁/壬)    | 6 (庚)          |
/// | 4 (戊/癸)    | 8 (壬)          |
fn jasi_stem_index(day_stem: HeavenlyStem) -> usize {
    (day_stem.index() % 5) * 2
}

/// Calculate the hour pillar (시주).
///
/// # Parameters
/// - `day_stem`: The day pillar's heavenly stem (effective day, after 야자시 adjustment)
/// - `birth_hour`: Birth hour 0-23
///
/// Note: For 야자시 (23:00-23:59), the caller should use the **effective** day stem
/// (i.e., next day's day stem) since 야자시 advances the day.
pub fn calculate_hour_pillar(day_stem: HeavenlyStem, birth_hour: u8) -> GanZhi {
    let branch = hour_to_branch(birth_hour);
    let branch_index = branch.index(); // 0=子, 1=丑, ..., 11=亥

    let jasi_stem = jasi_stem_index(day_stem);
    let stem_index = (jasi_stem + branch_index) % 10;

    GanZhi {
        stem: HeavenlyStem::from_index(stem_index),
        branch,
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, HeavenlyStem};

    // --- hour_to_branch tests ---

    #[test]
    fn hour_to_branch_boundaries() {
        assert_eq!(hour_to_branch(0), EarthlyBranch::Ja);
        assert_eq!(hour_to_branch(23), EarthlyBranch::Ja);
        assert_eq!(hour_to_branch(1), EarthlyBranch::Chuk);
        assert_eq!(hour_to_branch(2), EarthlyBranch::Chuk);
        assert_eq!(hour_to_branch(11), EarthlyBranch::O);
        assert_eq!(hour_to_branch(12), EarthlyBranch::O);
        assert_eq!(hour_to_branch(22), EarthlyBranch::Hae);
        assert_eq!(hour_to_branch(21), EarthlyBranch::Hae);
    }

    #[test]
    fn hour_to_branch_all_12_periods() {
        let expected = [
            (0, EarthlyBranch::Ja),
            (1, EarthlyBranch::Chuk),
            (3, EarthlyBranch::In),
            (5, EarthlyBranch::Myo),
            (7, EarthlyBranch::Jin),
            (9, EarthlyBranch::Sa),
            (11, EarthlyBranch::O),
            (13, EarthlyBranch::Mi),
            (15, EarthlyBranch::Sin),
            (17, EarthlyBranch::Yu),
            (19, EarthlyBranch::Sul),
            (21, EarthlyBranch::Hae),
        ];
        for (hour, branch) in expected {
            assert_eq!(
                hour_to_branch(hour),
                branch,
                "hour {} should map to {:?}",
                hour,
                branch
            );
        }
    }

    // --- 日上起時法 tests ---

    #[test]
    fn day_stem_gap_jasi() {
        // 甲日 子시 -> 甲子
        let gz = calculate_hour_pillar(HeavenlyStem::Gap, 0);
        assert_eq!(gz.stem, HeavenlyStem::Gap);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
        assert_eq!(format!("{}", gz), "甲子");
    }

    #[test]
    fn day_stem_gap_chuksi() {
        // 甲日 丑시 -> 乙丑
        let gz = calculate_hour_pillar(HeavenlyStem::Gap, 1);
        assert_eq!(gz.stem, HeavenlyStem::Eul);
        assert_eq!(gz.branch, EarthlyBranch::Chuk);
        assert_eq!(format!("{}", gz), "乙丑");
    }

    #[test]
    fn day_stem_eul_jasi() {
        // 乙日 子시 -> 丙子
        let gz = calculate_hour_pillar(HeavenlyStem::Eul, 0);
        assert_eq!(gz.stem, HeavenlyStem::Byeong);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
        assert_eq!(format!("{}", gz), "丙子");
    }

    #[test]
    fn day_stem_byeong_jasi() {
        // 丙日 子시 -> 戊子
        let gz = calculate_hour_pillar(HeavenlyStem::Byeong, 0);
        assert_eq!(gz.stem, HeavenlyStem::Mu);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
        assert_eq!(format!("{}", gz), "戊子");
    }

    #[test]
    fn day_stem_jeong_jasi() {
        // 丁日 子시 -> 庚子
        let gz = calculate_hour_pillar(HeavenlyStem::Jeong, 0);
        assert_eq!(gz.stem, HeavenlyStem::Gyeong);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
        assert_eq!(format!("{}", gz), "庚子");
    }

    #[test]
    fn day_stem_jeong_hour23() {
        // 丁日 23시 (야자시 -> 子시) -> 庚子
        // Note: hour 23 maps to 子 branch, same as hour 0
        let gz = calculate_hour_pillar(HeavenlyStem::Jeong, 23);
        assert_eq!(gz.stem, HeavenlyStem::Gyeong);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
        assert_eq!(format!("{}", gz), "庚子");
    }

    #[test]
    fn day_stem_mu_jasi() {
        // 戊日 子시 -> 壬子
        let gz = calculate_hour_pillar(HeavenlyStem::Mu, 0);
        assert_eq!(gz.stem, HeavenlyStem::Im);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
        assert_eq!(format!("{}", gz), "壬子");
    }

    #[test]
    fn day_stem_gi_jasi() {
        // 己日 子시 -> 甲子 (same group as 甲日)
        let gz = calculate_hour_pillar(HeavenlyStem::Gi, 0);
        assert_eq!(gz.stem, HeavenlyStem::Gap);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
    }

    #[test]
    fn day_stem_gyeong_jasi() {
        // 庚日 子시 -> 丙子 (same group as 乙日)
        let gz = calculate_hour_pillar(HeavenlyStem::Gyeong, 0);
        assert_eq!(gz.stem, HeavenlyStem::Byeong);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
    }

    #[test]
    fn day_stem_gye_jasi() {
        // 癸日 子시 -> 壬子 (same group as 戊日)
        let gz = calculate_hour_pillar(HeavenlyStem::Gye, 0);
        assert_eq!(gz.stem, HeavenlyStem::Im);
        assert_eq!(gz.branch, EarthlyBranch::Ja);
    }

    // --- Full cycle verification ---

    #[test]
    fn all_five_day_groups_produce_correct_jasi_stems() {
        // Verify the 日上起時法 table for all 10 day stems
        let expected_jasi_stems = [
            (HeavenlyStem::Gap, HeavenlyStem::Gap),     // 甲 -> 甲
            (HeavenlyStem::Eul, HeavenlyStem::Byeong),  // 乙 -> 丙
            (HeavenlyStem::Byeong, HeavenlyStem::Mu),   // 丙 -> 戊
            (HeavenlyStem::Jeong, HeavenlyStem::Gyeong), // 丁 -> 庚
            (HeavenlyStem::Mu, HeavenlyStem::Im),       // 戊 -> 壬
            (HeavenlyStem::Gi, HeavenlyStem::Gap),      // 己 -> 甲
            (HeavenlyStem::Gyeong, HeavenlyStem::Byeong), // 庚 -> 丙
            (HeavenlyStem::Sin, HeavenlyStem::Mu),      // 辛 -> 戊
            (HeavenlyStem::Im, HeavenlyStem::Gyeong),   // 壬 -> 庚
            (HeavenlyStem::Gye, HeavenlyStem::Im),      // 癸 -> 壬
        ];

        for (day_stem, expected_jasi_stem) in expected_jasi_stems {
            let gz = calculate_hour_pillar(day_stem, 0);
            assert_eq!(
                gz.stem, expected_jasi_stem,
                "Day stem {:?}: expected 子시 stem {:?}, got {:?}",
                day_stem, expected_jasi_stem, gz.stem,
            );
        }
    }

    #[test]
    fn hour_pillar_12_periods_sequential() {
        // For 甲日, verify all 12 시진 produce sequential stems
        let day_stem = HeavenlyStem::Gap;
        let hours = [0, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21];

        for (i, &hour) in hours.iter().enumerate() {
            let gz = calculate_hour_pillar(day_stem, hour);
            assert_eq!(gz.branch.index(), i);
            assert_eq!(gz.stem.index(), i % 10);
        }
    }
}
