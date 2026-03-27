//! Core types for 사주 analysis.
//!
//! Defines enums and structs for 십신 (Ten Gods), 오행 균형 (Five Element Balance),
//! 지장간 (Hidden Stems), 신강/신약 (Day Master Strength), and the aggregate
//! SajuAnalysis result.

use crate::calendar::types::{FiveElement, HeavenlyStem};
use serde::{Deserialize, Serialize};
use std::fmt;

// ---------------------------------------------------------------------------
// ElementRelation (오행 관계)
// ---------------------------------------------------------------------------

/// The five possible relationships between two elements in the 상생/상극 cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ElementRelation {
    /// 비화 - Same element (e.g., Wood-Wood)
    Same,
    /// 내가 생하는 (식상) - I generate the target (e.g., Wood generates Fire)
    IGenerate,
    /// 나를 생하는 (인성) - Target generates me (e.g., Water generates Wood)
    GeneratesMe,
    /// 내가 극하는 (재성) - I control the target (e.g., Wood controls Earth)
    IControl,
    /// 나를 극하는 (관성) - Target controls me (e.g., Metal controls Wood)
    ControlsMe,
}

// ---------------------------------------------------------------------------
// TenGod (십신/十神)
// ---------------------------------------------------------------------------

/// The Ten Gods (십신/十神) of 사주 analysis.
///
/// Each god is determined by the combination of an ElementRelation and
/// whether the day master and the target stem share the same yin-yang polarity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TenGod {
    /// 비견 (比肩) - Same element, same yinyang
    BiGyeon,
    /// 겁재 (劫財) - Same element, different yinyang
    GeobJae,
    /// 식신 (食神) - I generate, same yinyang
    SikSin,
    /// 상관 (傷官) - I generate, different yinyang
    SangGwan,
    /// 편인 (偏印) - Generates me, same yinyang
    PyeonIn,
    /// 정인 (正印) - Generates me, different yinyang
    JeongIn,
    /// 편재 (偏財) - I control, same yinyang
    PyeonJae,
    /// 정재 (正財) - I control, different yinyang
    JeongJae,
    /// 편관 (偏官) - Controls me, same yinyang
    PyeonGwan,
    /// 정관 (正官) - Controls me, different yinyang
    JeongGwan,
}

impl TenGod {
    /// Returns the Korean name (한글).
    pub fn korean_name(&self) -> &'static str {
        match self {
            TenGod::BiGyeon => "비견",
            TenGod::GeobJae => "겁재",
            TenGod::SikSin => "식신",
            TenGod::SangGwan => "상관",
            TenGod::PyeonIn => "편인",
            TenGod::JeongIn => "정인",
            TenGod::PyeonJae => "편재",
            TenGod::JeongJae => "정재",
            TenGod::PyeonGwan => "편관",
            TenGod::JeongGwan => "정관",
        }
    }

    /// Returns the Hanja name (한자).
    pub fn hanja_name(&self) -> &'static str {
        match self {
            TenGod::BiGyeon => "比肩",
            TenGod::GeobJae => "劫財",
            TenGod::SikSin => "食神",
            TenGod::SangGwan => "傷官",
            TenGod::PyeonIn => "偏印",
            TenGod::JeongIn => "正印",
            TenGod::PyeonJae => "偏財",
            TenGod::JeongJae => "正財",
            TenGod::PyeonGwan => "偏官",
            TenGod::JeongGwan => "正官",
        }
    }

    /// Returns the English name.
    pub fn english_name(&self) -> &'static str {
        match self {
            TenGod::BiGyeon => "Parallel",
            TenGod::GeobJae => "Rob Wealth",
            TenGod::SikSin => "Eating God",
            TenGod::SangGwan => "Hurting Officer",
            TenGod::PyeonIn => "Indirect Seal",
            TenGod::JeongIn => "Direct Seal",
            TenGod::PyeonJae => "Indirect Wealth",
            TenGod::JeongJae => "Direct Wealth",
            TenGod::PyeonGwan => "Seven Killings",
            TenGod::JeongGwan => "Direct Officer",
        }
    }
}

impl fmt::Display for TenGod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.korean_name(), self.hanja_name())
    }
}

// ---------------------------------------------------------------------------
// TenGodAnalysis (십신 분석 결과)
// ---------------------------------------------------------------------------

/// Result of 십신 analysis for all four pillars.
///
/// The day stem is always 비견 (BiGyeon) since it is the reference (일간/日干).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenGodAnalysis {
    /// 십신 of the year stem relative to the day master
    pub year_stem: TenGod,
    /// 십신 of the month stem relative to the day master
    pub month_stem: TenGod,
    /// 십신 of the day stem (always BiGyeon -- self reference)
    pub day_stem: TenGod,
    /// 십신 of the hour stem relative to the day master (None if hour unknown)
    pub hour_stem: Option<TenGod>,
}

// ---------------------------------------------------------------------------
// FiveElementBalance (오행 균형)
// ---------------------------------------------------------------------------

/// Balance of the five elements across the four pillars.
///
/// Counts can represent either the basic 8 elements (4 stems + 4 branches)
/// or an extended count including 지장간 hidden stems.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiveElementBalance {
    /// Count of Wood (목) elements
    pub wood: u8,
    /// Count of Fire (화) elements
    pub fire: u8,
    /// Count of Earth (토) elements
    pub earth: u8,
    /// Count of Metal (금) elements
    pub metal: u8,
    /// Count of Water (수) elements
    pub water: u8,
    /// Total element count (sum of all five)
    pub total: u8,
    /// The most frequent element
    pub dominant: FiveElement,
    /// The least frequent element
    pub deficient: FiveElement,
}

// ---------------------------------------------------------------------------
// DayMasterStrength (신강/신약)
// ---------------------------------------------------------------------------

/// Strength analysis of the day master (일간).
///
/// Determines whether the day master is strong (신강) or weak (신약)
/// by counting supporting vs. weakening elements among the other pillars.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DayMasterStrength {
    /// Whether the day master is strong (신강 = true, 신약 = false)
    pub is_strong: bool,
    /// Count of supporting ten gods (비겁 + 인성) among other pillars
    pub supporting_count: u8,
    /// Count of weakening ten gods (식상 + 재성 + 관성) among other pillars
    pub weakening_count: u8,
    /// Whether the month branch element supports the day master
    pub month_support: bool,
}

// ---------------------------------------------------------------------------
// HiddenStemsAnalysis (지장간 분석 결과)
// ---------------------------------------------------------------------------

/// Hidden stems (지장간/地藏干) for all four pillar branches.
///
/// Each earthly branch contains 1-3 hidden heavenly stems representing
/// 본기 (main), 중기 (middle), and 여기 (residual) energies.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HiddenStemsAnalysis {
    /// Hidden stems in the year branch
    pub year: Vec<HeavenlyStem>,
    /// Hidden stems in the month branch
    pub month: Vec<HeavenlyStem>,
    /// Hidden stems in the day branch
    pub day: Vec<HeavenlyStem>,
    /// Hidden stems in the hour branch (None if hour unknown)
    pub hour: Option<Vec<HeavenlyStem>>,
}

// ---------------------------------------------------------------------------
// SajuAnalysis (사주 종합 분석)
// ---------------------------------------------------------------------------

/// Aggregate deterministic analysis of a 사주 (Four Pillars).
///
/// Combines all sub-analyses into a single result that can be used
/// as input for AI interpretation prompts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SajuAnalysis {
    /// Ten Gods (십신) for each pillar's stem
    pub ten_gods: TenGodAnalysis,
    /// Five Element (오행) balance across pillars
    pub element_balance: FiveElementBalance,
    /// Day Master (일간) strength analysis
    pub day_master_strength: DayMasterStrength,
    /// Hidden Stems (지장간) for each pillar's branch
    pub hidden_stems: HiddenStemsAnalysis,
}
