//! 오행 균형 (Five Element Balance) analysis.
//!
//! Counts the distribution of five elements across the four pillars,
//! both from the basic 8 positions (4 stems + 4 branches) and
//! extended with 지장간 hidden stems.

use crate::calendar::types::{FiveElement, FourPillars, HeavenlyStem};
use crate::analysis::hidden_stems::hidden_stems;
use crate::analysis::types::FiveElementBalance;

// ---------------------------------------------------------------------------
// Element counting helpers
// ---------------------------------------------------------------------------

/// The 상생 priority order for tie-breaking: Wood < Fire < Earth < Metal < Water
const ELEMENT_PRIORITY: [FiveElement; 5] = [
    FiveElement::Wood,
    FiveElement::Fire,
    FiveElement::Earth,
    FiveElement::Metal,
    FiveElement::Water,
];

/// Build a `FiveElementBalance` from raw element counts.
fn build_balance(counts: [u8; 5]) -> FiveElementBalance {
    let total: u8 = counts.iter().sum();

    // Find dominant (highest count, first in priority order for ties)
    let max_count = *counts.iter().max().unwrap_or(&0);
    let dominant = ELEMENT_PRIORITY
        .iter()
        .enumerate()
        .filter(|(i, _)| counts[*i] == max_count)
        .map(|(_, e)| *e)
        .next()
        .unwrap_or(FiveElement::Wood);

    // Find deficient (lowest count, first in priority order for ties)
    let min_count = *counts.iter().min().unwrap_or(&0);
    let deficient = ELEMENT_PRIORITY
        .iter()
        .enumerate()
        .filter(|(i, _)| counts[*i] == min_count)
        .map(|(_, e)| *e)
        .next()
        .unwrap_or(FiveElement::Wood);

    FiveElementBalance {
        wood: counts[0],
        fire: counts[1],
        earth: counts[2],
        metal: counts[3],
        water: counts[4],
        total,
        dominant,
        deficient,
    }
}

/// Map a FiveElement to its index in the counts array.
fn element_index(e: FiveElement) -> usize {
    match e {
        FiveElement::Wood => 0,
        FiveElement::Fire => 1,
        FiveElement::Earth => 2,
        FiveElement::Metal => 3,
        FiveElement::Water => 4,
    }
}

/// Add a stem's element to the counts array.
fn count_stem(counts: &mut [u8; 5], stem: HeavenlyStem) {
    counts[element_index(stem.element())] += 1;
}

// ---------------------------------------------------------------------------
// Basic element counting (8 positions)
// ---------------------------------------------------------------------------

/// Count the five elements from the basic 8 positions in FourPillars:
/// 4 heavenly stems + 4 earthly branches (or 3+3 if hour is unknown).
///
/// Determines dominant and deficient elements. Ties are broken by
/// 상생 priority order: Wood < Fire < Earth < Metal < Water.
pub fn count_elements(pillars: &FourPillars) -> FiveElementBalance {
    let mut counts = [0u8; 5];

    // Count stems
    counts[element_index(pillars.year.stem.element())] += 1;
    counts[element_index(pillars.month.stem.element())] += 1;
    counts[element_index(pillars.day.stem.element())] += 1;
    if let Some(hour) = pillars.hour {
        counts[element_index(hour.stem.element())] += 1;
    }

    // Count branches
    counts[element_index(pillars.year.branch.element())] += 1;
    counts[element_index(pillars.month.branch.element())] += 1;
    counts[element_index(pillars.day.branch.element())] += 1;
    if let Some(hour) = pillars.hour {
        counts[element_index(hour.branch.element())] += 1;
    }

    build_balance(counts)
}

// ---------------------------------------------------------------------------
// Extended element counting (with 지장간)
// ---------------------------------------------------------------------------

/// Count the five elements including 지장간 (hidden stems) for detailed analysis.
///
/// Adds the hidden stems from each branch to the basic stem + branch count.
pub fn count_elements_with_hidden(pillars: &FourPillars) -> FiveElementBalance {
    let mut counts = [0u8; 5];

    // Count stems
    count_stem(&mut counts, pillars.year.stem);
    count_stem(&mut counts, pillars.month.stem);
    count_stem(&mut counts, pillars.day.stem);
    if let Some(hour) = pillars.hour {
        count_stem(&mut counts, hour.stem);
    }

    // Count branches
    counts[element_index(pillars.year.branch.element())] += 1;
    counts[element_index(pillars.month.branch.element())] += 1;
    counts[element_index(pillars.day.branch.element())] += 1;
    if let Some(hour) = pillars.hour {
        counts[element_index(hour.branch.element())] += 1;
    }

    // Count hidden stems
    for stem in hidden_stems(pillars.year.branch) {
        count_stem(&mut counts, *stem);
    }
    for stem in hidden_stems(pillars.month.branch) {
        count_stem(&mut counts, *stem);
    }
    for stem in hidden_stems(pillars.day.branch) {
        count_stem(&mut counts, *stem);
    }
    if let Some(hour) = pillars.hour {
        for stem in hidden_stems(hour.branch) {
            count_stem(&mut counts, *stem);
        }
    }

    build_balance(counts)
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, GanZhi};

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
    fn test_count_elements_gap_ja_byeong_in_im_o_gyeong_sul() {
        // 甲子 丙寅 壬午 庚戌
        // Stems: 甲(Wood), 丙(Fire), 壬(Water), 庚(Metal)
        // Branches: 子(Water), 寅(Wood), 午(Fire), 戌(Earth)
        // Expected: Wood:2, Fire:2, Earth:1, Metal:1, Water:2
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Byeong, EarthlyBranch::In,
            HeavenlyStem::Im, EarthlyBranch::O,
            Some(HeavenlyStem::Gyeong), Some(EarthlyBranch::Sul),
        );

        let balance = count_elements(&pillars);
        assert_eq!(balance.wood, 2);
        assert_eq!(balance.fire, 2);
        assert_eq!(balance.earth, 1);
        assert_eq!(balance.metal, 1);
        assert_eq!(balance.water, 2);
        assert_eq!(balance.total, 8);
        // Dominant: Wood (first in priority among 2s)
        assert_eq!(balance.dominant, FiveElement::Wood);
        // Deficient: Earth (first in priority among 1s)
        assert_eq!(balance.deficient, FiveElement::Earth);
    }

    #[test]
    fn test_count_elements_without_hour() {
        // 甲子 丙寅 壬午 (no hour)
        // Stems: 甲(Wood), 丙(Fire), 壬(Water)
        // Branches: 子(Water), 寅(Wood), 午(Fire)
        // Expected: Wood:2, Fire:2, Water:2, total=6
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Byeong, EarthlyBranch::In,
            HeavenlyStem::Im, EarthlyBranch::O,
            None, None,
        );

        let balance = count_elements(&pillars);
        assert_eq!(balance.wood, 2);
        assert_eq!(balance.fire, 2);
        assert_eq!(balance.earth, 0);
        assert_eq!(balance.metal, 0);
        assert_eq!(balance.water, 2);
        assert_eq!(balance.total, 6);
    }

    #[test]
    fn test_all_wood_dominant() {
        // 甲寅 乙卯 甲寅 乙卯
        // All Wood stems and branches -> Wood = 8
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::In,
            HeavenlyStem::Eul, EarthlyBranch::Myo,
            HeavenlyStem::Gap, EarthlyBranch::In,
            Some(HeavenlyStem::Eul), Some(EarthlyBranch::Myo),
        );

        let balance = count_elements(&pillars);
        assert_eq!(balance.wood, 8);
        assert_eq!(balance.total, 8);
        assert_eq!(balance.dominant, FiveElement::Wood);
        // All others are 0, deficient = first in priority with 0 = Fire
        // (Wood has 8 so it's not deficient)
        assert_eq!(balance.deficient, FiveElement::Fire);
    }

    #[test]
    fn test_tie_breaking_by_priority() {
        // When multiple elements tie, the first in priority order wins.
        // 甲子 丙寅 壬午 (no hour) -> Wood:2, Fire:2, Water:2
        // Dominant: Wood (first in priority among ties)
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Byeong, EarthlyBranch::In,
            HeavenlyStem::Im, EarthlyBranch::O,
            None, None,
        );

        let balance = count_elements(&pillars);
        assert_eq!(balance.dominant, FiveElement::Wood);
        // Earth and Metal are 0, deficient = Earth (first in priority)
        assert_eq!(balance.deficient, FiveElement::Earth);
    }

    #[test]
    fn test_count_elements_with_hidden_basic() {
        // 甲子 丙寅 壬午 庚戌
        // Basic: Wood:2, Fire:2, Earth:1, Metal:1, Water:2
        // Hidden stems:
        //   子: [癸(Water)]
        //   寅: [甲(Wood), 丙(Fire), 戊(Earth)]
        //   午: [丁(Fire), 己(Earth)]
        //   戌: [戊(Earth), 辛(Metal), 丁(Fire)]
        // Added hidden: Wood:1, Fire:3, Earth:3, Metal:1, Water:1
        // Total with hidden: Wood:3, Fire:5, Earth:4, Metal:2, Water:3
        let pillars = make_pillars(
            HeavenlyStem::Gap, EarthlyBranch::Ja,
            HeavenlyStem::Byeong, EarthlyBranch::In,
            HeavenlyStem::Im, EarthlyBranch::O,
            Some(HeavenlyStem::Gyeong), Some(EarthlyBranch::Sul),
        );

        let balance = count_elements_with_hidden(&pillars);
        assert_eq!(balance.wood, 3);
        assert_eq!(balance.fire, 5);
        assert_eq!(balance.earth, 4);
        assert_eq!(balance.metal, 2);
        assert_eq!(balance.water, 3);
        assert_eq!(balance.total, 17);
        assert_eq!(balance.dominant, FiveElement::Fire);
        assert_eq!(balance.deficient, FiveElement::Metal);
    }

    #[test]
    fn test_element_index_mapping() {
        assert_eq!(element_index(FiveElement::Wood), 0);
        assert_eq!(element_index(FiveElement::Fire), 1);
        assert_eq!(element_index(FiveElement::Earth), 2);
        assert_eq!(element_index(FiveElement::Metal), 3);
        assert_eq!(element_index(FiveElement::Water), 4);
    }
}
