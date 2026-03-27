//! 사주 analysis module
//!
//! Provides deterministic 사주 analysis: 십신 (Ten Gods), 오행 균형 (Five Element Balance),
//! 지장간 (Hidden Stems), 신강/신약 (Day Master Strength).
//!
//! # Usage
//! ```ignore
//! use saju_engine::analysis::{analyze_saju, SajuAnalysis};
//!
//! let analysis: SajuAnalysis = analyze_saju(&pillars);
//! ```

pub mod types;
pub mod ten_gods;
pub mod hidden_stems;
pub mod five_elements;
pub mod day_master;

pub use types::*;
pub use ten_gods::{analyze_ten_gods, determine_ten_god, element_relation, generates, controls};
pub use hidden_stems::{hidden_stems as get_hidden_stems, analyze_hidden_stems};
pub use five_elements::{count_elements, count_elements_with_hidden};
pub use day_master::analyze_day_master;

use crate::calendar::types::FourPillars;

// ---------------------------------------------------------------------------
// Unified analysis entry point
// ---------------------------------------------------------------------------

/// Perform a complete deterministic analysis of a 사주 (Four Pillars).
///
/// Aggregates all sub-analyses into a single `SajuAnalysis`:
/// - 십신 (Ten Gods) for each pillar's stem
/// - 오행 균형 (Five Element Balance) from basic 8 positions
/// - 신강/신약 (Day Master Strength)
/// - 지장간 (Hidden Stems) for each pillar's branch
///
/// The result can be serialized and used as structured input for AI interpretation.
pub fn analyze_saju(pillars: &FourPillars) -> SajuAnalysis {
    SajuAnalysis {
        ten_gods: analyze_ten_gods(pillars),
        element_balance: count_elements(pillars),
        day_master_strength: analyze_day_master(pillars),
        hidden_stems: analyze_hidden_stems(pillars),
    }
}

// ===========================================================================
// Integration Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, GanZhi, HeavenlyStem, FiveElement};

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
    fn test_full_analysis_gap_ja_byeong_in_im_o_gyeong_sul() {
        // 甲子 丙寅 壬午 庚戌
        // Day master = 壬 (Water, Yang)
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Byeong, EarthlyBranch::In,
            HeavenlyStem::Im, EarthlyBranch::O,
            Some(HeavenlyStem::Gyeong), Some(EarthlyBranch::Sul),
        );

        let analysis = analyze_saju(&pillars);

        // Ten Gods
        assert_eq!(analysis.ten_gods.year_stem, TenGod::SikSin);      // 壬 vs 甲: IGenerate, yang+yang
        assert_eq!(analysis.ten_gods.month_stem, TenGod::PyeonJae);    // 壬 vs 丙: IControl, yang+yang
        assert_eq!(analysis.ten_gods.day_stem, TenGod::BiGyeon);       // always self
        assert_eq!(analysis.ten_gods.hour_stem, Some(TenGod::PyeonIn));// 壬 vs 庚: GeneratesMe, yang+yang

        // Element Balance (basic 8 positions)
        assert_eq!(analysis.element_balance.wood, 2);
        assert_eq!(analysis.element_balance.fire, 2);
        assert_eq!(analysis.element_balance.earth, 1);
        assert_eq!(analysis.element_balance.metal, 1);
        assert_eq!(analysis.element_balance.water, 2);
        assert_eq!(analysis.element_balance.total, 8);

        // Day Master Strength
        assert!(!analysis.day_master_strength.is_strong);
        assert_eq!(analysis.day_master_strength.supporting_count, 1);
        assert_eq!(analysis.day_master_strength.weakening_count, 2);

        // Hidden Stems
        assert_eq!(analysis.hidden_stems.year, vec![HeavenlyStem::Gye]);
        assert_eq!(analysis.hidden_stems.month, vec![
            HeavenlyStem::Gap, HeavenlyStem::Byeong, HeavenlyStem::Mu
        ]);
        assert_eq!(analysis.hidden_stems.day, vec![HeavenlyStem::Jeong, HeavenlyStem::Gi]);
        assert!(analysis.hidden_stems.hour.is_some());
    }

    #[test]
    fn test_full_analysis_without_hour() {
        // 甲子 丙寅 壬午 (no hour)
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Byeong, EarthlyBranch::In,
            HeavenlyStem::Im, EarthlyBranch::O,
            None, None,
        );

        let analysis = analyze_saju(&pillars);

        // Hour components should be None
        assert!(analysis.ten_gods.hour_stem.is_none());
        assert!(analysis.hidden_stems.hour.is_none());

        // Balance should have 6 elements (3 stems + 3 branches)
        assert_eq!(analysis.element_balance.total, 6);
    }

    #[test]
    fn test_all_same_element_saju() {
        // All Wood: 甲寅 乙卯 甲寅 乙卯
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::In,
            HeavenlyStem::Eul, EarthlyBranch::Myo,
            HeavenlyStem::Gap, EarthlyBranch::In,
            Some(HeavenlyStem::Eul), Some(EarthlyBranch::Myo),
        );

        let analysis = analyze_saju(&pillars);

        // All Wood dominant
        assert_eq!(analysis.element_balance.wood, 8);
        assert_eq!(analysis.element_balance.dominant, FiveElement::Wood);

        // Day master = 甲 (Wood Yang)
        // Year: 甲 -> BiGyeon (supporting)
        // Month: 乙 -> GeobJae (supporting)
        // Hour: 乙 -> GeobJae (supporting)
        assert_eq!(analysis.ten_gods.year_stem, TenGod::BiGyeon);
        assert_eq!(analysis.ten_gods.month_stem, TenGod::GeobJae);
        assert_eq!(analysis.ten_gods.hour_stem, Some(TenGod::GeobJae));

        // Should be very strong
        assert!(analysis.day_master_strength.is_strong);
        assert_eq!(analysis.day_master_strength.supporting_count, 3);
        assert_eq!(analysis.day_master_strength.weakening_count, 0);
    }

    #[test]
    fn test_analysis_with_all_different_elements() {
        // Mixed elements: 甲子 丙辰 庚午 壬戌
        // Stems: 甲(Wood), 丙(Fire), 庚(Metal day master), 壬(Water)
        // Branches: 子(Water), 辰(Earth), 午(Fire), 戌(Earth)
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Byeong, EarthlyBranch::Jin,
            HeavenlyStem::Gyeong, EarthlyBranch::O,
            Some(HeavenlyStem::Im), Some(EarthlyBranch::Sul),
        );

        let analysis = analyze_saju(&pillars);

        // Day master = 庚 (Metal, Yang)
        // 庚 vs 甲: Metal controls Wood? No, Metal generates... wait:
        //   Metal element vs Wood element: Metal controls Wood -> but that means
        //   for 庚 (day master Metal), 甲 (target Wood): I(Metal) control Wood -> IControl -> same yang = PyeonJae
        assert_eq!(analysis.ten_gods.year_stem, TenGod::PyeonJae);  // Metal controls Wood
        // 庚 vs 丙: Fire controls Metal -> ControlsMe, yang+yang -> PyeonGwan
        assert_eq!(analysis.ten_gods.month_stem, TenGod::PyeonGwan);
        // 庚 vs 壬: Metal generates Water -> IGenerate, yang+yang -> SikSin
        assert_eq!(analysis.ten_gods.hour_stem, Some(TenGod::SikSin));

        // Balance: Wood:1, Fire:2, Earth:2, Metal:1, Water:2 = 8
        assert_eq!(analysis.element_balance.total, 8);
    }

    #[test]
    fn test_analysis_serializable() {
        // Verify that SajuAnalysis can be serialized to JSON
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Byeong, EarthlyBranch::In,
            HeavenlyStem::Im, EarthlyBranch::O,
            Some(HeavenlyStem::Gyeong), Some(EarthlyBranch::Sul),
        );

        let analysis = analyze_saju(&pillars);
        let json = serde_json::to_string(&analysis);
        assert!(json.is_ok(), "SajuAnalysis should be serializable to JSON");

        let json_str = json.unwrap();
        assert!(json_str.contains("BiGyeon"));
        assert!(json_str.contains("wood"));
        assert!(json_str.contains("is_strong"));
    }

    #[test]
    fn test_analyze_saju_returns_correct_type() {
        // Verify the function signature and return type
        let pillars = FourPillars {
            year: GanZhi { stem: HeavenlyStem::Gap, branch: EarthlyBranch::Ja },
            month: GanZhi { stem: HeavenlyStem::Byeong, branch: EarthlyBranch::In },
            day: GanZhi { stem: HeavenlyStem::Im, branch: EarthlyBranch::O },
            hour: None,
        };

        let _analysis: SajuAnalysis = analyze_saju(&pillars);
    }
}
