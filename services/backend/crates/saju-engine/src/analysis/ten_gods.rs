//! 십신 (Ten Gods) determination logic.
//!
//! Given a day master (일간) and a target heavenly stem, determines the
//! 십신 relationship using the 오행 상생/상극 cycle and yin-yang polarity.

use crate::calendar::types::{FiveElement, FourPillars, HeavenlyStem};
use crate::analysis::types::{ElementRelation, TenGod, TenGodAnalysis};

// ---------------------------------------------------------------------------
// 상생 (Generation) cycle
// ---------------------------------------------------------------------------

/// Returns `true` if `source` generates `target` in the 상생 cycle.
///
/// Wood -> Fire -> Earth -> Metal -> Water -> Wood
pub fn generates(source: FiveElement, target: FiveElement) -> bool {
    matches!(
        (source, target),
        (FiveElement::Wood, FiveElement::Fire)
            | (FiveElement::Fire, FiveElement::Earth)
            | (FiveElement::Earth, FiveElement::Metal)
            | (FiveElement::Metal, FiveElement::Water)
            | (FiveElement::Water, FiveElement::Wood)
    )
}

// ---------------------------------------------------------------------------
// 상극 (Control) cycle
// ---------------------------------------------------------------------------

/// Returns `true` if `source` controls `target` in the 상극 cycle.
///
/// Wood -> Earth -> Water -> Fire -> Metal -> Wood
pub fn controls(source: FiveElement, target: FiveElement) -> bool {
    matches!(
        (source, target),
        (FiveElement::Wood, FiveElement::Earth)
            | (FiveElement::Earth, FiveElement::Water)
            | (FiveElement::Water, FiveElement::Fire)
            | (FiveElement::Fire, FiveElement::Metal)
            | (FiveElement::Metal, FiveElement::Wood)
    )
}

// ---------------------------------------------------------------------------
// Element relation
// ---------------------------------------------------------------------------

/// Determine the relationship from `me` to `target` using 상생/상극 cycles.
pub fn element_relation(me: FiveElement, target: FiveElement) -> ElementRelation {
    if me == target {
        ElementRelation::Same
    } else if generates(me, target) {
        ElementRelation::IGenerate
    } else if generates(target, me) {
        ElementRelation::GeneratesMe
    } else if controls(me, target) {
        ElementRelation::IControl
    } else {
        // controls(target, me) must be true
        ElementRelation::ControlsMe
    }
}

// ---------------------------------------------------------------------------
// 십신 determination
// ---------------------------------------------------------------------------

/// Determine the 십신 (Ten God) of `target_stem` relative to `day_stem` (일간).
///
/// The mapping uses two dimensions:
/// 1. The ElementRelation between the day master's element and the target's element
/// 2. Whether they share the same yin-yang polarity (편 = same, 정 = different)
///
/// | Relation     | Same YinYang (편) | Different YinYang (정) |
/// |-------------|-------------------|----------------------|
/// | Same        | 비견 (BiGyeon)     | 겁재 (GeobJae)       |
/// | IGenerate   | 식신 (SikSin)      | 상관 (SangGwan)      |
/// | GeneratesMe | 편인 (PyeonIn)     | 정인 (JeongIn)       |
/// | IControl    | 편재 (PyeonJae)    | 정재 (JeongJae)      |
/// | ControlsMe  | 편관 (PyeonGwan)   | 정관 (JeongGwan)     |
pub fn determine_ten_god(day_stem: HeavenlyStem, target_stem: HeavenlyStem) -> TenGod {
    let relation = element_relation(day_stem.element(), target_stem.element());
    let same_yinyang = day_stem.yinyang() == target_stem.yinyang();

    match (relation, same_yinyang) {
        (ElementRelation::Same, true) => TenGod::BiGyeon,
        (ElementRelation::Same, false) => TenGod::GeobJae,
        (ElementRelation::IGenerate, true) => TenGod::SikSin,
        (ElementRelation::IGenerate, false) => TenGod::SangGwan,
        (ElementRelation::GeneratesMe, true) => TenGod::PyeonIn,
        (ElementRelation::GeneratesMe, false) => TenGod::JeongIn,
        (ElementRelation::IControl, true) => TenGod::PyeonJae,
        (ElementRelation::IControl, false) => TenGod::JeongJae,
        (ElementRelation::ControlsMe, true) => TenGod::PyeonGwan,
        (ElementRelation::ControlsMe, false) => TenGod::JeongGwan,
    }
}

// ---------------------------------------------------------------------------
// FourPillars analysis
// ---------------------------------------------------------------------------

/// Analyze the 십신 for all four pillar stems.
///
/// The day stem (일간) is the reference point. It is always 비견 (BiGyeon)
/// relative to itself.
pub fn analyze_ten_gods(pillars: &FourPillars) -> TenGodAnalysis {
    let day_stem = pillars.day.stem;

    TenGodAnalysis {
        year_stem: determine_ten_god(day_stem, pillars.year.stem),
        month_stem: determine_ten_god(day_stem, pillars.month.stem),
        day_stem: TenGod::BiGyeon, // always self
        hour_stem: pillars.hour.map(|h| determine_ten_god(day_stem, h.stem)),
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, GanZhi};

    // -----------------------------------------------------------------------
    // 상생 cycle tests
    // -----------------------------------------------------------------------

    #[test]
    fn test_wood_generates_fire() {
        assert!(generates(FiveElement::Wood, FiveElement::Fire));
    }

    #[test]
    fn test_fire_generates_earth() {
        assert!(generates(FiveElement::Fire, FiveElement::Earth));
    }

    #[test]
    fn test_earth_generates_metal() {
        assert!(generates(FiveElement::Earth, FiveElement::Metal));
    }

    #[test]
    fn test_metal_generates_water() {
        assert!(generates(FiveElement::Metal, FiveElement::Water));
    }

    #[test]
    fn test_water_generates_wood() {
        assert!(generates(FiveElement::Water, FiveElement::Wood));
    }

    #[test]
    fn test_no_reverse_generation() {
        // Fire does NOT generate Wood
        assert!(!generates(FiveElement::Fire, FiveElement::Wood));
    }

    // -----------------------------------------------------------------------
    // 상극 cycle tests
    // -----------------------------------------------------------------------

    #[test]
    fn test_wood_controls_earth() {
        assert!(controls(FiveElement::Wood, FiveElement::Earth));
    }

    #[test]
    fn test_metal_controls_wood() {
        assert!(controls(FiveElement::Metal, FiveElement::Wood));
    }

    #[test]
    fn test_no_reverse_control() {
        // Wood does NOT control Metal
        assert!(!controls(FiveElement::Wood, FiveElement::Metal));
    }

    // -----------------------------------------------------------------------
    // element_relation tests
    // -----------------------------------------------------------------------

    #[test]
    fn test_same_element() {
        assert_eq!(
            element_relation(FiveElement::Wood, FiveElement::Wood),
            ElementRelation::Same
        );
    }

    #[test]
    fn test_i_generate() {
        assert_eq!(
            element_relation(FiveElement::Wood, FiveElement::Fire),
            ElementRelation::IGenerate
        );
    }

    #[test]
    fn test_generates_me() {
        assert_eq!(
            element_relation(FiveElement::Wood, FiveElement::Water),
            ElementRelation::GeneratesMe
        );
    }

    #[test]
    fn test_i_control() {
        assert_eq!(
            element_relation(FiveElement::Wood, FiveElement::Earth),
            ElementRelation::IControl
        );
    }

    #[test]
    fn test_controls_me() {
        assert_eq!(
            element_relation(FiveElement::Wood, FiveElement::Metal),
            ElementRelation::ControlsMe
        );
    }

    // -----------------------------------------------------------------------
    // 甲 (Gap, Wood Yang) day master: all 10 stems
    // -----------------------------------------------------------------------

    #[test]
    fn test_gap_gap_is_bigyeon() {
        // 甲 vs 甲: Same element, same yinyang -> 비견
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Gap), TenGod::BiGyeon);
    }

    #[test]
    fn test_gap_eul_is_geobjae() {
        // 甲 vs 乙: Wood-Wood (Same), yang vs yin (different) -> 겁재
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Eul), TenGod::GeobJae);
    }

    #[test]
    fn test_gap_byeong_is_siksin() {
        // 甲 vs 丙: Wood->Fire (IGenerate), yang+yang (same) -> 식신
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Byeong), TenGod::SikSin);
    }

    #[test]
    fn test_gap_jeong_is_sanggwan() {
        // 甲 vs 丁: Wood->Fire (IGenerate), yang+yin (different) -> 상관
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Jeong), TenGod::SangGwan);
    }

    #[test]
    fn test_gap_mu_is_pyeonjae() {
        // 甲 vs 戊: Wood->Earth (IControl), yang+yang (same) -> 편재
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Mu), TenGod::PyeonJae);
    }

    #[test]
    fn test_gap_gi_is_jeongjae() {
        // 甲 vs 己: Wood->Earth (IControl), yang+yin (different) -> 정재
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Gi), TenGod::JeongJae);
    }

    #[test]
    fn test_gap_gyeong_is_pyeongwan() {
        // 甲 vs 庚: Metal->Wood (ControlsMe), yang+yang (same) -> 편관
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Gyeong), TenGod::PyeonGwan);
    }

    #[test]
    fn test_gap_sin_is_jeonggwan() {
        // 甲 vs 辛: Metal->Wood (ControlsMe), yang+yin (different) -> 정관
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Sin), TenGod::JeongGwan);
    }

    #[test]
    fn test_gap_im_is_pyeonin() {
        // 甲 vs 壬: Water->Wood (GeneratesMe), yang+yang (same) -> 편인
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Im), TenGod::PyeonIn);
    }

    #[test]
    fn test_gap_gye_is_jeongin() {
        // 甲 vs 癸: Water->Wood (GeneratesMe), yang+yin (different) -> 정인
        assert_eq!(determine_ten_god(HeavenlyStem::Gap, HeavenlyStem::Gye), TenGod::JeongIn);
    }

    // -----------------------------------------------------------------------
    // 壬 (Im, Water Yang) day master: selected stems
    // -----------------------------------------------------------------------

    #[test]
    fn test_im_byeong_is_pyeonjae() {
        // 壬 vs 丙: Water->Fire (IControl), yang+yang (same) -> 편재
        assert_eq!(determine_ten_god(HeavenlyStem::Im, HeavenlyStem::Byeong), TenGod::PyeonJae);
    }

    #[test]
    fn test_im_gap_is_siksin() {
        // 壬 vs 甲: Water->Wood (IGenerate), yang+yang (same) -> 식신
        assert_eq!(determine_ten_god(HeavenlyStem::Im, HeavenlyStem::Gap), TenGod::SikSin);
    }

    #[test]
    fn test_im_gyeong_is_pyeonin() {
        // 壬 vs 庚: Metal->Water (GeneratesMe), yang+yang (same) -> 편인
        assert_eq!(determine_ten_god(HeavenlyStem::Im, HeavenlyStem::Gyeong), TenGod::PyeonIn);
    }

    #[test]
    fn test_im_mu_is_pyeongwan() {
        // 壬 vs 戊: Earth->Water (ControlsMe), yang+yang (same) -> 편관
        assert_eq!(determine_ten_god(HeavenlyStem::Im, HeavenlyStem::Mu), TenGod::PyeonGwan);
    }

    #[test]
    fn test_im_gi_is_jeonggwan() {
        // 壬 vs 己: Earth->Water (ControlsMe), yang+yin (different) -> 정관
        assert_eq!(determine_ten_god(HeavenlyStem::Im, HeavenlyStem::Gi), TenGod::JeongGwan);
    }

    // -----------------------------------------------------------------------
    // 乙 (Eul, Wood Yin) day master: yin-yang flips
    // -----------------------------------------------------------------------

    #[test]
    fn test_eul_gap_is_geobjae() {
        // 乙 vs 甲: Wood-Wood (Same), yin+yang (different) -> 겁재
        assert_eq!(determine_ten_god(HeavenlyStem::Eul, HeavenlyStem::Gap), TenGod::GeobJae);
    }

    #[test]
    fn test_eul_eul_is_bigyeon() {
        // 乙 vs 乙: Wood-Wood (Same), yin+yin (same) -> 비견
        assert_eq!(determine_ten_god(HeavenlyStem::Eul, HeavenlyStem::Eul), TenGod::BiGyeon);
    }

    #[test]
    fn test_eul_jeong_is_siksin() {
        // 乙 vs 丁: Wood->Fire (IGenerate), yin+yin (same) -> 식신
        assert_eq!(determine_ten_god(HeavenlyStem::Eul, HeavenlyStem::Jeong), TenGod::SikSin);
    }

    // -----------------------------------------------------------------------
    // Full FourPillars analysis test
    // -----------------------------------------------------------------------

    #[test]
    fn test_analyze_four_pillars_gap_ja_byeong_in_im_o_gyeong_sul() {
        // 甲子 丙寅 壬午 庚戌
        // Day master = 壬 (Im, Water Yang)
        let pillars = FourPillars {
            year: GanZhi { stem: HeavenlyStem::Gap, branch: EarthlyBranch::Ja },
            month: GanZhi { stem: HeavenlyStem::Byeong, branch: EarthlyBranch::In },
            day: GanZhi { stem: HeavenlyStem::Im, branch: EarthlyBranch::O },
            hour: Some(GanZhi { stem: HeavenlyStem::Gyeong, branch: EarthlyBranch::Sul }),
        };

        let result = analyze_ten_gods(&pillars);

        // 壬 vs 甲: Water->Wood (IGenerate), yang+yang -> 식신
        assert_eq!(result.year_stem, TenGod::SikSin);
        // 壬 vs 丙: Water->Fire (IControl), yang+yang -> 편재
        assert_eq!(result.month_stem, TenGod::PyeonJae);
        // Day is always BiGyeon
        assert_eq!(result.day_stem, TenGod::BiGyeon);
        // 壬 vs 庚: Metal->Water (GeneratesMe), yang+yang -> 편인
        assert_eq!(result.hour_stem, Some(TenGod::PyeonIn));
    }

    #[test]
    fn test_analyze_without_hour() {
        let pillars = FourPillars {
            year: GanZhi { stem: HeavenlyStem::Gap, branch: EarthlyBranch::Ja },
            month: GanZhi { stem: HeavenlyStem::Byeong, branch: EarthlyBranch::In },
            day: GanZhi { stem: HeavenlyStem::Im, branch: EarthlyBranch::O },
            hour: None,
        };

        let result = analyze_ten_gods(&pillars);
        assert!(result.hour_stem.is_none());
    }

    // -----------------------------------------------------------------------
    // Display tests
    // -----------------------------------------------------------------------

    #[test]
    fn test_ten_god_display() {
        assert_eq!(format!("{}", TenGod::BiGyeon), "비견 (比肩)");
        assert_eq!(format!("{}", TenGod::PyeonGwan), "편관 (偏官)");
    }

    #[test]
    fn test_ten_god_english_name() {
        assert_eq!(TenGod::BiGyeon.english_name(), "Parallel");
        assert_eq!(TenGod::PyeonGwan.english_name(), "Seven Killings");
    }
}
