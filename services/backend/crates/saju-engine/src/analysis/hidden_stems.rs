//! 지장간 (Hidden Stems / 地藏干) lookup table and analysis.
//!
//! Each earthly branch contains 1-3 hidden heavenly stems representing
//! the 본기 (main), 중기 (middle), and 여기 (residual) energies.

use crate::calendar::types::{EarthlyBranch, FourPillars, HeavenlyStem};
use crate::analysis::types::HiddenStemsAnalysis;

// ---------------------------------------------------------------------------
// 지장간 data table
// ---------------------------------------------------------------------------

/// Returns the hidden stems (지장간) for a given earthly branch.
///
/// The returned slice is ordered: 본기 (main), 중기 (middle), 여기 (residual).
/// Some branches have only 1 or 2 hidden stems.
///
/// | Branch  | 본기 (Main) | 중기 (Middle) | 여기 (Residual) |
/// |---------|-------------|---------------|-----------------|
/// | 子 (자) | 癸          |               |                 |
/// | 丑 (축) | 己          | 癸            | 辛              |
/// | 寅 (인) | 甲          | 丙            | 戊              |
/// | 卯 (묘) | 乙          |               |                 |
/// | 辰 (진) | 戊          | 乙            | 癸              |
/// | 巳 (사) | 丙          | 庚            | 戊              |
/// | 午 (오) | 丁          | 己            |                 |
/// | 未 (미) | 己          | 丁            | 乙              |
/// | 申 (신) | 庚          | 壬            | 戊              |
/// | 酉 (유) | 辛          |               |                 |
/// | 戌 (술) | 戊          | 辛            | 丁              |
/// | 亥 (해) | 壬          | 甲            |                 |
pub fn hidden_stems(branch: EarthlyBranch) -> &'static [HeavenlyStem] {
    use HeavenlyStem::*;

    match branch {
        EarthlyBranch::Ja => &[Gye],
        EarthlyBranch::Chuk => &[Gi, Gye, Sin],
        EarthlyBranch::In => &[Gap, Byeong, Mu],
        EarthlyBranch::Myo => &[Eul],
        EarthlyBranch::Jin => &[Mu, Eul, Gye],
        EarthlyBranch::Sa => &[Byeong, Gyeong, Mu],
        EarthlyBranch::O => &[Jeong, Gi],
        EarthlyBranch::Mi => &[Gi, Jeong, Eul],
        EarthlyBranch::Sin => &[Gyeong, Im, Mu],
        EarthlyBranch::Yu => &[Sin],
        EarthlyBranch::Sul => &[Mu, Sin, Jeong],
        EarthlyBranch::Hae => &[Im, Gap],
    }
}

// ---------------------------------------------------------------------------
// FourPillars analysis
// ---------------------------------------------------------------------------

/// Analyze the hidden stems for all four pillar branches.
pub fn analyze_hidden_stems(pillars: &FourPillars) -> HiddenStemsAnalysis {
    HiddenStemsAnalysis {
        year: hidden_stems(pillars.year.branch).to_vec(),
        month: hidden_stems(pillars.month.branch).to_vec(),
        day: hidden_stems(pillars.day.branch).to_vec(),
        hour: pillars.hour.map(|h| hidden_stems(h.branch).to_vec()),
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // -----------------------------------------------------------------------
    // All 12 branches
    // -----------------------------------------------------------------------

    #[test]
    fn test_ja_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Ja);
        assert_eq!(stems, &[HeavenlyStem::Gye]);
    }

    #[test]
    fn test_chuk_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Chuk);
        assert_eq!(stems, &[HeavenlyStem::Gi, HeavenlyStem::Gye, HeavenlyStem::Sin]);
    }

    #[test]
    fn test_in_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::In);
        assert_eq!(stems, &[HeavenlyStem::Gap, HeavenlyStem::Byeong, HeavenlyStem::Mu]);
    }

    #[test]
    fn test_myo_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Myo);
        assert_eq!(stems, &[HeavenlyStem::Eul]);
    }

    #[test]
    fn test_jin_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Jin);
        assert_eq!(stems, &[HeavenlyStem::Mu, HeavenlyStem::Eul, HeavenlyStem::Gye]);
    }

    #[test]
    fn test_sa_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Sa);
        assert_eq!(stems, &[HeavenlyStem::Byeong, HeavenlyStem::Gyeong, HeavenlyStem::Mu]);
    }

    #[test]
    fn test_o_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::O);
        assert_eq!(stems, &[HeavenlyStem::Jeong, HeavenlyStem::Gi]);
    }

    #[test]
    fn test_mi_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Mi);
        assert_eq!(stems, &[HeavenlyStem::Gi, HeavenlyStem::Jeong, HeavenlyStem::Eul]);
    }

    #[test]
    fn test_sin_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Sin);
        assert_eq!(stems, &[HeavenlyStem::Gyeong, HeavenlyStem::Im, HeavenlyStem::Mu]);
    }

    #[test]
    fn test_yu_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Yu);
        assert_eq!(stems, &[HeavenlyStem::Sin]);
    }

    #[test]
    fn test_sul_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Sul);
        assert_eq!(stems, &[HeavenlyStem::Mu, HeavenlyStem::Sin, HeavenlyStem::Jeong]);
    }

    #[test]
    fn test_hae_hidden_stems() {
        let stems = hidden_stems(EarthlyBranch::Hae);
        assert_eq!(stems, &[HeavenlyStem::Im, HeavenlyStem::Gap]);
    }

    // -----------------------------------------------------------------------
    // Branch stem count validation
    // -----------------------------------------------------------------------

    #[test]
    fn test_single_stem_branches() {
        // 子, 卯, 酉 have only 1 hidden stem (본기 only)
        assert_eq!(hidden_stems(EarthlyBranch::Ja).len(), 1);
        assert_eq!(hidden_stems(EarthlyBranch::Myo).len(), 1);
        assert_eq!(hidden_stems(EarthlyBranch::Yu).len(), 1);
    }

    #[test]
    fn test_double_stem_branches() {
        // 午, 亥 have 2 hidden stems (본기 + 중기)
        assert_eq!(hidden_stems(EarthlyBranch::O).len(), 2);
        assert_eq!(hidden_stems(EarthlyBranch::Hae).len(), 2);
    }

    #[test]
    fn test_triple_stem_branches() {
        // 丑, 寅, 辰, 巳, 未, 申, 戌 have 3 hidden stems
        assert_eq!(hidden_stems(EarthlyBranch::Chuk).len(), 3);
        assert_eq!(hidden_stems(EarthlyBranch::In).len(), 3);
        assert_eq!(hidden_stems(EarthlyBranch::Jin).len(), 3);
        assert_eq!(hidden_stems(EarthlyBranch::Sa).len(), 3);
        assert_eq!(hidden_stems(EarthlyBranch::Mi).len(), 3);
        assert_eq!(hidden_stems(EarthlyBranch::Sin).len(), 3);
        assert_eq!(hidden_stems(EarthlyBranch::Sul).len(), 3);
    }

    // -----------------------------------------------------------------------
    // FourPillars hidden stems analysis
    // -----------------------------------------------------------------------

    #[test]
    fn test_analyze_hidden_stems_with_hour() {
        use crate::calendar::types::GanZhi;

        // 甲子 丙寅 壬午 庚戌
        let pillars = FourPillars {
            year: GanZhi { stem: HeavenlyStem::Gap, branch: EarthlyBranch::Ja },
            month: GanZhi { stem: HeavenlyStem::Byeong, branch: EarthlyBranch::In },
            day: GanZhi { stem: HeavenlyStem::Im, branch: EarthlyBranch::O },
            hour: Some(GanZhi { stem: HeavenlyStem::Gyeong, branch: EarthlyBranch::Sul }),
        };

        let result = analyze_hidden_stems(&pillars);
        assert_eq!(result.year, vec![HeavenlyStem::Gye]);
        assert_eq!(result.month, vec![HeavenlyStem::Gap, HeavenlyStem::Byeong, HeavenlyStem::Mu]);
        assert_eq!(result.day, vec![HeavenlyStem::Jeong, HeavenlyStem::Gi]);
        assert_eq!(
            result.hour,
            Some(vec![HeavenlyStem::Mu, HeavenlyStem::Sin, HeavenlyStem::Jeong])
        );
    }

    #[test]
    fn test_analyze_hidden_stems_without_hour() {
        use crate::calendar::types::GanZhi;

        let pillars = FourPillars {
            year: GanZhi { stem: HeavenlyStem::Gap, branch: EarthlyBranch::Ja },
            month: GanZhi { stem: HeavenlyStem::Byeong, branch: EarthlyBranch::In },
            day: GanZhi { stem: HeavenlyStem::Im, branch: EarthlyBranch::O },
            hour: None,
        };

        let result = analyze_hidden_stems(&pillars);
        assert!(result.hour.is_none());
    }
}
