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
// Tests for Task 1 (HeavenlyStem) + FiveElement + YinYang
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
}
