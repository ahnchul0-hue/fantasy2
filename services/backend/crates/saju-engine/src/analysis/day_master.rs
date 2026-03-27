//! 신강/신약 (Day Master Strength) determination.
//!
//! Analyzes whether the day master (일간) is strong (신강) or weak (신약)
//! based on the supporting vs. weakening ten gods among the other pillars,
//! with month branch support as a tiebreaker.

use crate::calendar::types::FourPillars;
use crate::analysis::ten_gods::{determine_ten_god, generates};
use crate::analysis::types::{DayMasterStrength, TenGod};

/// Analyze the strength of the day master (일간).
///
/// # Strength Determination
///
/// - **Supporting** (비겁 + 인성): 비견, 겁재, 편인, 정인
/// - **Weakening** (식상 + 재성 + 관성): 식신, 상관, 편재, 정재, 편관, 정관
/// - **Month support**: month branch element generates or equals day master element
/// - **Strong** if: supporting > weakening, OR (supporting == weakening AND month_support)
pub fn analyze_day_master(pillars: &FourPillars) -> DayMasterStrength {
    let day_stem = pillars.day.stem;
    let day_element = day_stem.element();

    // Collect ten gods for other pillar stems
    let mut supporting_count: u8 = 0;
    let mut weakening_count: u8 = 0;

    // Helper to categorize a ten god
    let classify = |god: TenGod, supporting: &mut u8, weakening: &mut u8| {
        match god {
            TenGod::BiGyeon | TenGod::GeobJae | TenGod::PyeonIn | TenGod::JeongIn => {
                *supporting += 1;
            }
            TenGod::SikSin
            | TenGod::SangGwan
            | TenGod::PyeonJae
            | TenGod::JeongJae
            | TenGod::PyeonGwan
            | TenGod::JeongGwan => {
                *weakening += 1;
            }
        }
    };

    // Year stem
    classify(
        determine_ten_god(day_stem, pillars.year.stem),
        &mut supporting_count,
        &mut weakening_count,
    );

    // Month stem
    classify(
        determine_ten_god(day_stem, pillars.month.stem),
        &mut supporting_count,
        &mut weakening_count,
    );

    // Hour stem (if present)
    if let Some(hour) = pillars.hour {
        classify(
            determine_ten_god(day_stem, hour.stem),
            &mut supporting_count,
            &mut weakening_count,
        );
    }

    // Month branch support: check if month branch element generates or equals day master element
    let month_branch_element = pillars.month.branch.element();
    let month_support =
        month_branch_element == day_element || generates(month_branch_element, day_element);

    // Determine strength
    let is_strong = if supporting_count > weakening_count {
        true
    } else if supporting_count == weakening_count {
        month_support
    } else {
        false
    };

    DayMasterStrength {
        is_strong,
        supporting_count,
        weakening_count,
        month_support,
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, GanZhi, HeavenlyStem};

    fn make_pillars(
        y_stem: HeavenlyStem, y_branch: EarthlyBranch,
        m_stem: HeavenlyStem, m_branch: EarthlyBranch,
        d_stem: HeavenlyStem, d_branch: EarthlyBranch,
        h_stem: Option<HeavenlyStem>, h_branch: Option<EarthlyBranch>,
    ) -> FourPillars {
        FourPillars {
            year: GanZhi { stem: y_stem, branch: y_branch },
            month: GanZhi { stem: m_stem, branch: m_branch },
            day: GanZhi { stem: d_stem, branch: d_branch },
            hour: match (h_stem, h_branch) {
                (Some(s), Some(b)) => Some(GanZhi { stem: s, branch: b }),
                _ => None,
            },
        }
    }

    #[test]
    fn test_strong_day_master() {
        // Day master = 甲 (Wood, Yang)
        // Year: 壬(Water=generates Wood -> 편인=supporting)
        // Month: 甲(Wood=same -> 비견=supporting) + 寅(Wood=same element -> month_support=true)
        // Hour: 癸(Water=generates Wood -> 정인=supporting)
        // Supporting: 3, Weakening: 0 -> 신강
        let pillars = make_pillars(
            HeavenlyStem::Im, EarthlyBranch::Ja,     // 壬子
            HeavenlyStem::Gap, EarthlyBranch::In,     // 甲寅
            HeavenlyStem::Gap, EarthlyBranch::In,     // 甲寅 (day master)
            Some(HeavenlyStem::Gye), Some(EarthlyBranch::Hae), // 癸亥
        );

        let result = analyze_day_master(&pillars);
        assert!(result.is_strong);
        assert_eq!(result.supporting_count, 3);
        assert_eq!(result.weakening_count, 0);
        assert!(result.month_support); // 寅=Wood generates/equals 甲=Wood
    }

    #[test]
    fn test_weak_day_master() {
        // Day master = 甲 (Wood, Yang)
        // Year: 庚(Metal controls Wood -> 편관=weakening)
        // Month: 丙(Fire, Wood generates Fire -> 식신=weakening) + 午(Fire -> no month support)
        // Hour: 戊(Earth, Wood controls Earth -> 편재=weakening)
        // Supporting: 0, Weakening: 3 -> 신약
        let pillars = make_pillars(
            HeavenlyStem::Gyeong, EarthlyBranch::Sin,  // 庚申
            HeavenlyStem::Byeong, EarthlyBranch::O,    // 丙午
            HeavenlyStem::Gap, EarthlyBranch::In,       // 甲寅 (day master)
            Some(HeavenlyStem::Mu), Some(EarthlyBranch::Jin), // 戊辰
        );

        let result = analyze_day_master(&pillars);
        assert!(!result.is_strong);
        assert_eq!(result.supporting_count, 0);
        assert_eq!(result.weakening_count, 3);
        assert!(!result.month_support); // 午=Fire does not generate/equal Wood
    }

    #[test]
    fn test_tie_with_month_support_strong() {
        // Day master = 甲 (Wood, Yang)
        // Year: 庚(Metal controls Wood -> 편관=weakening)
        // Month: 壬(Water generates Wood -> 편인=supporting) + 亥(Water generates Wood -> support)
        // Hour: None
        // Supporting: 1, Weakening: 1, month_support=true -> 신강
        let pillars = make_pillars(
            HeavenlyStem::Gyeong, EarthlyBranch::Sin,
            HeavenlyStem::Im, EarthlyBranch::Hae,
            HeavenlyStem::Gap, EarthlyBranch::In,
            None, None,
        );

        let result = analyze_day_master(&pillars);
        assert_eq!(result.supporting_count, 1);
        assert_eq!(result.weakening_count, 1);
        assert!(result.month_support); // 亥=Water generates Wood
        assert!(result.is_strong);
    }

    #[test]
    fn test_tie_without_month_support_weak() {
        // Day master = 甲 (Wood, Yang)
        // Year: 壬(Water generates Wood -> 편인=supporting)
        // Month: 庚(Metal controls Wood -> 편관=weakening) + 申(Metal -> no support for Wood)
        // Hour: None
        // Supporting: 1, Weakening: 1, month_support=false -> 신약
        let pillars = make_pillars(
            HeavenlyStem::Im, EarthlyBranch::Ja,
            HeavenlyStem::Gyeong, EarthlyBranch::Sin,
            HeavenlyStem::Gap, EarthlyBranch::In,
            None, None,
        );

        let result = analyze_day_master(&pillars);
        assert_eq!(result.supporting_count, 1);
        assert_eq!(result.weakening_count, 1);
        assert!(!result.month_support); // 申=Metal does NOT generate Wood
        assert!(!result.is_strong);
    }

    #[test]
    fn test_im_day_master_with_gap_ja_byeong_in_gyeong_sul() {
        // 甲子 丙寅 壬午 庚戌
        // Day master = 壬 (Water, Yang)
        // Year: 甲(Wood, Water->Wood = IGenerate -> 식신=weakening)
        // Month: 丙(Fire, Water->Fire = IControl -> 편재=weakening)
        // Hour: 庚(Metal, Metal->Water = GeneratesMe -> 편인=supporting)
        // Supporting: 1, Weakening: 2
        // Month branch: 寅=Wood, Water generates Wood? No. Wood == Water? No. -> no month support
        // -> 신약
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Byeong, EarthlyBranch::In,
            HeavenlyStem::Im, EarthlyBranch::O,
            Some(HeavenlyStem::Gyeong), Some(EarthlyBranch::Sul),
        );

        let result = analyze_day_master(&pillars);
        assert_eq!(result.supporting_count, 1);
        assert_eq!(result.weakening_count, 2);
        assert!(!result.month_support);
        assert!(!result.is_strong);
    }

    #[test]
    fn test_month_support_same_element() {
        // Day master = 丙 (Fire, Yang)
        // Month branch = 午 (Fire) -> same element = month_support
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Gap, EarthlyBranch::O,      // 月支=午(Fire)
            HeavenlyStem::Byeong, EarthlyBranch::In,  // Day master = 丙(Fire)
            None, None,
        );

        let result = analyze_day_master(&pillars);
        assert!(result.month_support); // 午=Fire same as 丙=Fire
    }

    #[test]
    fn test_month_support_generates() {
        // Day master = 丙 (Fire, Yang)
        // Month branch = 寅 (Wood) -> Wood generates Fire = month_support
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Gap, EarthlyBranch::In,      // 月支=寅(Wood)
            HeavenlyStem::Byeong, EarthlyBranch::O,    // Day master = 丙(Fire)
            None, None,
        );

        let result = analyze_day_master(&pillars);
        assert!(result.month_support); // 寅=Wood generates Fire
    }
}
