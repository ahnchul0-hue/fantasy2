//! Core types for the 만세력 (ten-thousand-year calendar) engine.
//!
//! Defines the fundamental vocabulary: 천간 (Heavenly Stems), 지지 (Earthly Branches),
//! 오행 (Five Elements), 음양 (Yin-Yang), 간지 (GanZhi), 사주 (Four Pillars),
//! and related result/error types.

use serde::{Deserialize, Serialize};
use std::fmt;

// ---------------------------------------------------------------------------
// FiveElement (오행)
// ---------------------------------------------------------------------------

/// The Five Elements (오행/五行) of East Asian philosophy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FiveElement {
    /// 木 (목) - Wood
    Wood,
    /// 火 (화) - Fire
    Fire,
    /// 土 (토) - Earth
    Earth,
    /// 金 (금) - Metal
    Metal,
    /// 水 (수) - Water
    Water,
}

impl FiveElement {
    /// Returns the Korean name for this element.
    pub fn korean_name(&self) -> &'static str {
        match self {
            FiveElement::Wood => "목",
            FiveElement::Fire => "화",
            FiveElement::Earth => "토",
            FiveElement::Metal => "금",
            FiveElement::Water => "수",
        }
    }
}

impl fmt::Display for FiveElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hanja = match self {
            FiveElement::Wood => "木",
            FiveElement::Fire => "火",
            FiveElement::Earth => "土",
            FiveElement::Metal => "金",
            FiveElement::Water => "水",
        };
        write!(f, "{hanja}")
    }
}

// ---------------------------------------------------------------------------
// YinYang (음양)
// ---------------------------------------------------------------------------

/// Yin-Yang (음양/陰陽) polarity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum YinYang {
    /// 陽 (양) - Yang / positive / active
    Yang,
    /// 陰 (음) - Yin / negative / passive
    Yin,
}

impl YinYang {
    /// Returns the Korean name for this polarity.
    pub fn korean_name(&self) -> &'static str {
        match self {
            YinYang::Yang => "양",
            YinYang::Yin => "음",
        }
    }
}

impl fmt::Display for YinYang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hanja = match self {
            YinYang::Yang => "陽",
            YinYang::Yin => "陰",
        };
        write!(f, "{hanja}")
    }
}

// ---------------------------------------------------------------------------
// HeavenlyStem (천간/天干)
// ---------------------------------------------------------------------------

/// The 10 Heavenly Stems (천간/天干).
///
/// Each stem has an index (0-9), an associated element, and a yin-yang polarity.
/// Even indices are Yang, odd indices are Yin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeavenlyStem {
    /// 甲 (갑) - index 0, Wood, Yang
    Gap,
    /// 乙 (을) - index 1, Wood, Yin
    Eul,
    /// 丙 (병) - index 2, Fire, Yang
    Byeong,
    /// 丁 (정) - index 3, Fire, Yin
    Jeong,
    /// 戊 (무) - index 4, Earth, Yang
    Mu,
    /// 己 (기) - index 5, Earth, Yin
    Gi,
    /// 庚 (경) - index 6, Metal, Yang
    Gyeong,
    /// 辛 (신) - index 7, Metal, Yin
    Sin,
    /// 壬 (임) - index 8, Water, Yang
    Im,
    /// 癸 (계) - index 9, Water, Yin
    Gye,
}

/// All 10 stems in order for indexed lookup.
const STEMS: [HeavenlyStem; 10] = [
    HeavenlyStem::Gap,
    HeavenlyStem::Eul,
    HeavenlyStem::Byeong,
    HeavenlyStem::Jeong,
    HeavenlyStem::Mu,
    HeavenlyStem::Gi,
    HeavenlyStem::Gyeong,
    HeavenlyStem::Sin,
    HeavenlyStem::Im,
    HeavenlyStem::Gye,
];

impl HeavenlyStem {
    /// Create a `HeavenlyStem` from an index (wraps via `idx % 10`).
    pub fn from_index(idx: usize) -> Self {
        STEMS[idx % 10]
    }

    /// Returns the index (0..9) of this stem.
    pub fn index(&self) -> usize {
        match self {
            HeavenlyStem::Gap => 0,
            HeavenlyStem::Eul => 1,
            HeavenlyStem::Byeong => 2,
            HeavenlyStem::Jeong => 3,
            HeavenlyStem::Mu => 4,
            HeavenlyStem::Gi => 5,
            HeavenlyStem::Gyeong => 6,
            HeavenlyStem::Sin => 7,
            HeavenlyStem::Im => 8,
            HeavenlyStem::Gye => 9,
        }
    }

    /// Returns the Five Element associated with this stem.
    pub fn element(&self) -> FiveElement {
        match self {
            HeavenlyStem::Gap | HeavenlyStem::Eul => FiveElement::Wood,
            HeavenlyStem::Byeong | HeavenlyStem::Jeong => FiveElement::Fire,
            HeavenlyStem::Mu | HeavenlyStem::Gi => FiveElement::Earth,
            HeavenlyStem::Gyeong | HeavenlyStem::Sin => FiveElement::Metal,
            HeavenlyStem::Im | HeavenlyStem::Gye => FiveElement::Water,
        }
    }

    /// Returns the Yin-Yang polarity of this stem.
    /// Even indices (0,2,4,6,8) are Yang; odd indices (1,3,5,7,9) are Yin.
    pub fn yinyang(&self) -> YinYang {
        if self.index() % 2 == 0 {
            YinYang::Yang
        } else {
            YinYang::Yin
        }
    }

    /// Returns the Korean name (한글).
    pub fn korean_name(&self) -> &'static str {
        match self {
            HeavenlyStem::Gap => "갑",
            HeavenlyStem::Eul => "을",
            HeavenlyStem::Byeong => "병",
            HeavenlyStem::Jeong => "정",
            HeavenlyStem::Mu => "무",
            HeavenlyStem::Gi => "기",
            HeavenlyStem::Gyeong => "경",
            HeavenlyStem::Sin => "신",
            HeavenlyStem::Im => "임",
            HeavenlyStem::Gye => "계",
        }
    }
}

impl fmt::Display for HeavenlyStem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hanja = match self {
            HeavenlyStem::Gap => "甲",
            HeavenlyStem::Eul => "乙",
            HeavenlyStem::Byeong => "丙",
            HeavenlyStem::Jeong => "丁",
            HeavenlyStem::Mu => "戊",
            HeavenlyStem::Gi => "己",
            HeavenlyStem::Gyeong => "庚",
            HeavenlyStem::Sin => "辛",
            HeavenlyStem::Im => "壬",
            HeavenlyStem::Gye => "癸",
        };
        write!(f, "{hanja}")
    }
}

// ---------------------------------------------------------------------------
// EarthlyBranch (지지/地支)
// ---------------------------------------------------------------------------

/// The 12 Earthly Branches (지지/地支).
///
/// Each branch has an index (0-11), an associated element, and a yin-yang polarity.
/// Unlike stems, the yin-yang mapping is NOT simply even/odd -- it follows
/// the traditional irregular pattern from 사주 theory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EarthlyBranch {
    /// 子 (자) - index 0, Water, Yang
    Ja,
    /// 丑 (축) - index 1, Earth, Yin
    Chuk,
    /// 寅 (인) - index 2, Wood, Yang
    In,
    /// 卯 (묘) - index 3, Wood, Yin
    Myo,
    /// 辰 (진) - index 4, Earth, Yang
    Jin,
    /// 巳 (사) - index 5, Fire, Yin
    Sa,
    /// 午 (오) - index 6, Fire, Yang
    O,
    /// 未 (미) - index 7, Earth, Yin
    Mi,
    /// 申 (신) - index 8, Metal, Yang
    Sin,
    /// 酉 (유) - index 9, Metal, Yin
    Yu,
    /// 戌 (술) - index 10, Earth, Yang
    Sul,
    /// 亥 (해) - index 11, Water, Yin
    Hae,
}

/// All 12 branches in order for indexed lookup.
const BRANCHES: [EarthlyBranch; 12] = [
    EarthlyBranch::Ja,
    EarthlyBranch::Chuk,
    EarthlyBranch::In,
    EarthlyBranch::Myo,
    EarthlyBranch::Jin,
    EarthlyBranch::Sa,
    EarthlyBranch::O,
    EarthlyBranch::Mi,
    EarthlyBranch::Sin,
    EarthlyBranch::Yu,
    EarthlyBranch::Sul,
    EarthlyBranch::Hae,
];

impl EarthlyBranch {
    /// Create an `EarthlyBranch` from an index (wraps via `idx % 12`).
    pub fn from_index(idx: usize) -> Self {
        BRANCHES[idx % 12]
    }

    /// Returns the index (0..11) of this branch.
    pub fn index(&self) -> usize {
        match self {
            EarthlyBranch::Ja => 0,
            EarthlyBranch::Chuk => 1,
            EarthlyBranch::In => 2,
            EarthlyBranch::Myo => 3,
            EarthlyBranch::Jin => 4,
            EarthlyBranch::Sa => 5,
            EarthlyBranch::O => 6,
            EarthlyBranch::Mi => 7,
            EarthlyBranch::Sin => 8,
            EarthlyBranch::Yu => 9,
            EarthlyBranch::Sul => 10,
            EarthlyBranch::Hae => 11,
        }
    }

    /// Returns the Five Element associated with this branch.
    ///
    /// The branch-element mapping follows the traditional pattern:
    /// - Water: 子, 亥
    /// - Earth: 丑, 辰, 未, 戌
    /// - Wood: 寅, 卯
    /// - Fire: 巳, 午
    /// - Metal: 申, 酉
    pub fn element(&self) -> FiveElement {
        match self {
            EarthlyBranch::Ja | EarthlyBranch::Hae => FiveElement::Water,
            EarthlyBranch::Chuk | EarthlyBranch::Jin | EarthlyBranch::Mi | EarthlyBranch::Sul => {
                FiveElement::Earth
            }
            EarthlyBranch::In | EarthlyBranch::Myo => FiveElement::Wood,
            EarthlyBranch::Sa | EarthlyBranch::O => FiveElement::Fire,
            EarthlyBranch::Sin | EarthlyBranch::Yu => FiveElement::Metal,
        }
    }

    /// Returns the Yin-Yang polarity of this branch.
    ///
    /// The branch yin-yang pattern follows tradition:
    /// - Yang: 子(0), 寅(2), 辰(4), 午(6), 申(8), 戌(10)
    /// - Yin:  丑(1), 卯(3), 巳(5), 未(7), 酉(9), 亥(11)
    pub fn yinyang(&self) -> YinYang {
        if self.index() % 2 == 0 {
            YinYang::Yang
        } else {
            YinYang::Yin
        }
    }

    /// Returns the Korean name (한글).
    pub fn korean_name(&self) -> &'static str {
        match self {
            EarthlyBranch::Ja => "자",
            EarthlyBranch::Chuk => "축",
            EarthlyBranch::In => "인",
            EarthlyBranch::Myo => "묘",
            EarthlyBranch::Jin => "진",
            EarthlyBranch::Sa => "사",
            EarthlyBranch::O => "오",
            EarthlyBranch::Mi => "미",
            EarthlyBranch::Sin => "신",
            EarthlyBranch::Yu => "유",
            EarthlyBranch::Sul => "술",
            EarthlyBranch::Hae => "해",
        }
    }
}

impl fmt::Display for EarthlyBranch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let hanja = match self {
            EarthlyBranch::Ja => "子",
            EarthlyBranch::Chuk => "丑",
            EarthlyBranch::In => "寅",
            EarthlyBranch::Myo => "卯",
            EarthlyBranch::Jin => "辰",
            EarthlyBranch::Sa => "巳",
            EarthlyBranch::O => "午",
            EarthlyBranch::Mi => "未",
            EarthlyBranch::Sin => "申",
            EarthlyBranch::Yu => "酉",
            EarthlyBranch::Sul => "戌",
            EarthlyBranch::Hae => "亥",
        };
        write!(f, "{hanja}")
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // -- FiveElement tests --

    #[test]
    fn five_element_display() {
        assert_eq!(format!("{}", FiveElement::Wood), "木");
        assert_eq!(format!("{}", FiveElement::Fire), "火");
        assert_eq!(format!("{}", FiveElement::Earth), "土");
        assert_eq!(format!("{}", FiveElement::Metal), "金");
        assert_eq!(format!("{}", FiveElement::Water), "水");
    }

    #[test]
    fn five_element_korean() {
        assert_eq!(FiveElement::Wood.korean_name(), "목");
        assert_eq!(FiveElement::Fire.korean_name(), "화");
        assert_eq!(FiveElement::Earth.korean_name(), "토");
        assert_eq!(FiveElement::Metal.korean_name(), "금");
        assert_eq!(FiveElement::Water.korean_name(), "수");
    }

    // -- YinYang tests --

    #[test]
    fn yinyang_display() {
        assert_eq!(format!("{}", YinYang::Yang), "陽");
        assert_eq!(format!("{}", YinYang::Yin), "陰");
    }

    #[test]
    fn yinyang_korean() {
        assert_eq!(YinYang::Yang.korean_name(), "양");
        assert_eq!(YinYang::Yin.korean_name(), "음");
    }

    // -- HeavenlyStem tests --

    #[test]
    fn stem_from_index_basic() {
        assert_eq!(HeavenlyStem::from_index(0), HeavenlyStem::Gap);
        assert_eq!(HeavenlyStem::from_index(1), HeavenlyStem::Eul);
        assert_eq!(HeavenlyStem::from_index(9), HeavenlyStem::Gye);
    }

    #[test]
    fn stem_from_index_wraps() {
        assert_eq!(HeavenlyStem::from_index(10), HeavenlyStem::Gap);
        assert_eq!(HeavenlyStem::from_index(11), HeavenlyStem::Eul);
        assert_eq!(HeavenlyStem::from_index(20), HeavenlyStem::Gap);
    }

    #[test]
    fn stem_index_roundtrip() {
        for i in 0..10 {
            assert_eq!(HeavenlyStem::from_index(i).index(), i);
        }
    }

    #[test]
    fn stem_elements() {
        assert_eq!(HeavenlyStem::Gap.element(), FiveElement::Wood);
        assert_eq!(HeavenlyStem::Eul.element(), FiveElement::Wood);
        assert_eq!(HeavenlyStem::Byeong.element(), FiveElement::Fire);
        assert_eq!(HeavenlyStem::Jeong.element(), FiveElement::Fire);
        assert_eq!(HeavenlyStem::Mu.element(), FiveElement::Earth);
        assert_eq!(HeavenlyStem::Gi.element(), FiveElement::Earth);
        assert_eq!(HeavenlyStem::Gyeong.element(), FiveElement::Metal);
        assert_eq!(HeavenlyStem::Sin.element(), FiveElement::Metal);
        assert_eq!(HeavenlyStem::Im.element(), FiveElement::Water);
        assert_eq!(HeavenlyStem::Gye.element(), FiveElement::Water);
    }

    #[test]
    fn stem_yinyang() {
        assert_eq!(HeavenlyStem::Gap.yinyang(), YinYang::Yang);
        assert_eq!(HeavenlyStem::Eul.yinyang(), YinYang::Yin);
        assert_eq!(HeavenlyStem::Byeong.yinyang(), YinYang::Yang);
        assert_eq!(HeavenlyStem::Jeong.yinyang(), YinYang::Yin);
        assert_eq!(HeavenlyStem::Mu.yinyang(), YinYang::Yang);
        assert_eq!(HeavenlyStem::Gi.yinyang(), YinYang::Yin);
        assert_eq!(HeavenlyStem::Gyeong.yinyang(), YinYang::Yang);
        assert_eq!(HeavenlyStem::Sin.yinyang(), YinYang::Yin);
        assert_eq!(HeavenlyStem::Im.yinyang(), YinYang::Yang);
        assert_eq!(HeavenlyStem::Gye.yinyang(), YinYang::Yin);
    }

    #[test]
    fn stem_display() {
        assert_eq!(format!("{}", HeavenlyStem::Gap), "甲");
        assert_eq!(format!("{}", HeavenlyStem::Eul), "乙");
        assert_eq!(format!("{}", HeavenlyStem::Byeong), "丙");
        assert_eq!(format!("{}", HeavenlyStem::Jeong), "丁");
        assert_eq!(format!("{}", HeavenlyStem::Mu), "戊");
        assert_eq!(format!("{}", HeavenlyStem::Gi), "己");
        assert_eq!(format!("{}", HeavenlyStem::Gyeong), "庚");
        assert_eq!(format!("{}", HeavenlyStem::Sin), "辛");
        assert_eq!(format!("{}", HeavenlyStem::Im), "壬");
        assert_eq!(format!("{}", HeavenlyStem::Gye), "癸");
    }

    #[test]
    fn stem_korean_names() {
        assert_eq!(HeavenlyStem::Gap.korean_name(), "갑");
        assert_eq!(HeavenlyStem::Eul.korean_name(), "을");
        assert_eq!(HeavenlyStem::Gye.korean_name(), "계");
    }

    // -- EarthlyBranch tests --

    #[test]
    fn branch_from_index_basic() {
        assert_eq!(EarthlyBranch::from_index(0), EarthlyBranch::Ja);
        assert_eq!(EarthlyBranch::from_index(1), EarthlyBranch::Chuk);
        assert_eq!(EarthlyBranch::from_index(11), EarthlyBranch::Hae);
    }

    #[test]
    fn branch_from_index_wraps() {
        assert_eq!(EarthlyBranch::from_index(12), EarthlyBranch::Ja);
        assert_eq!(EarthlyBranch::from_index(13), EarthlyBranch::Chuk);
        assert_eq!(EarthlyBranch::from_index(24), EarthlyBranch::Ja);
    }

    #[test]
    fn branch_index_roundtrip() {
        for i in 0..12 {
            assert_eq!(EarthlyBranch::from_index(i).index(), i);
        }
    }

    #[test]
    fn branch_elements() {
        // Water: 子, 亥
        assert_eq!(EarthlyBranch::Ja.element(), FiveElement::Water);
        assert_eq!(EarthlyBranch::Hae.element(), FiveElement::Water);
        // Earth: 丑, 辰, 未, 戌
        assert_eq!(EarthlyBranch::Chuk.element(), FiveElement::Earth);
        assert_eq!(EarthlyBranch::Jin.element(), FiveElement::Earth);
        assert_eq!(EarthlyBranch::Mi.element(), FiveElement::Earth);
        assert_eq!(EarthlyBranch::Sul.element(), FiveElement::Earth);
        // Wood: 寅, 卯
        assert_eq!(EarthlyBranch::In.element(), FiveElement::Wood);
        assert_eq!(EarthlyBranch::Myo.element(), FiveElement::Wood);
        // Fire: 巳, 午
        assert_eq!(EarthlyBranch::Sa.element(), FiveElement::Fire);
        assert_eq!(EarthlyBranch::O.element(), FiveElement::Fire);
        // Metal: 申, 酉
        assert_eq!(EarthlyBranch::Sin.element(), FiveElement::Metal);
        assert_eq!(EarthlyBranch::Yu.element(), FiveElement::Metal);
    }

    #[test]
    fn branch_yinyang() {
        // Yang: 子(0), 寅(2), 辰(4), 午(6), 申(8), 戌(10)
        assert_eq!(EarthlyBranch::Ja.yinyang(), YinYang::Yang);
        assert_eq!(EarthlyBranch::In.yinyang(), YinYang::Yang);
        assert_eq!(EarthlyBranch::Jin.yinyang(), YinYang::Yang);
        assert_eq!(EarthlyBranch::O.yinyang(), YinYang::Yang);
        assert_eq!(EarthlyBranch::Sin.yinyang(), YinYang::Yang);
        assert_eq!(EarthlyBranch::Sul.yinyang(), YinYang::Yang);
        // Yin: 丑(1), 卯(3), 巳(5), 未(7), 酉(9), 亥(11)
        assert_eq!(EarthlyBranch::Chuk.yinyang(), YinYang::Yin);
        assert_eq!(EarthlyBranch::Myo.yinyang(), YinYang::Yin);
        assert_eq!(EarthlyBranch::Sa.yinyang(), YinYang::Yin);
        assert_eq!(EarthlyBranch::Mi.yinyang(), YinYang::Yin);
        assert_eq!(EarthlyBranch::Yu.yinyang(), YinYang::Yin);
        assert_eq!(EarthlyBranch::Hae.yinyang(), YinYang::Yin);
    }

    #[test]
    fn branch_display() {
        assert_eq!(format!("{}", EarthlyBranch::Ja), "子");
        assert_eq!(format!("{}", EarthlyBranch::Chuk), "丑");
        assert_eq!(format!("{}", EarthlyBranch::In), "寅");
        assert_eq!(format!("{}", EarthlyBranch::Myo), "卯");
        assert_eq!(format!("{}", EarthlyBranch::Jin), "辰");
        assert_eq!(format!("{}", EarthlyBranch::Sa), "巳");
        assert_eq!(format!("{}", EarthlyBranch::O), "午");
        assert_eq!(format!("{}", EarthlyBranch::Mi), "未");
        assert_eq!(format!("{}", EarthlyBranch::Sin), "申");
        assert_eq!(format!("{}", EarthlyBranch::Yu), "酉");
        assert_eq!(format!("{}", EarthlyBranch::Sul), "戌");
        assert_eq!(format!("{}", EarthlyBranch::Hae), "亥");
    }

    #[test]
    fn branch_korean_names() {
        assert_eq!(EarthlyBranch::Ja.korean_name(), "자");
        assert_eq!(EarthlyBranch::Chuk.korean_name(), "축");
        assert_eq!(EarthlyBranch::Hae.korean_name(), "해");
    }
}
