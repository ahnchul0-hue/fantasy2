//! Prompt builder that composes system prompt + data + instructions into a BuiltPrompt.
//!
//! The builder is the main entry point for creating prompts. It orchestrates
//! the three prompt modules (system, data, instruction) and generates a
//! deterministic cache key for Redis caching.

use sha2::{Digest, Sha256};

use crate::analysis::types::SajuAnalysis;
use crate::calendar::types::{FourPillars, SajuResult};
use crate::prompts::data_module::build_data_section;
use crate::prompts::instruction_module::build_instruction;
use crate::prompts::system_prompt::build_system_prompt;
use crate::prompts::types::{BuiltPrompt, ReadingType};

// ---------------------------------------------------------------------------
// PromptBuilder
// ---------------------------------------------------------------------------

/// Builder that composes all prompt modules into a ready-to-send BuiltPrompt.
///
/// # Example (conceptual)
/// ```ignore
/// let builder = PromptBuilder::new("v1.0");
/// let prompt = builder.build(ReadingType::Basic, &saju_result, &analysis);
/// // prompt.system -> system prompt with anti-hallucination directives
/// // prompt.user_message -> saju data table + interpretation instructions
/// // prompt.cache_key_hash -> "saju:reading:<sha256>"
/// ```
pub struct PromptBuilder {
    version: String,
}

impl PromptBuilder {
    /// Create a new PromptBuilder with the given template version.
    ///
    /// The version string is included in the cache key, allowing different
    /// prompt versions to be cached separately for A/B testing.
    pub fn new(version: &str) -> Self {
        Self {
            version: version.to_string(),
        }
    }

    /// Build a complete prompt for the given reading type and saju data.
    ///
    /// Composes:
    /// 1. **System prompt** (role, tone, anti-hallucination) -> `BuiltPrompt.system`
    /// 2. **Data section** (saju tables) + **Instruction section** -> `BuiltPrompt.user_message`
    /// 3. **Cache key** (SHA-256 of pillars + reading_type + version) -> `BuiltPrompt.cache_key_hash`
    pub fn build(
        &self,
        reading_type: ReadingType,
        saju_result: &SajuResult,
        analysis: &SajuAnalysis,
    ) -> BuiltPrompt {
        let system = build_system_prompt(&reading_type);
        let data = build_data_section(saju_result, analysis);
        let instruction = build_instruction(&reading_type);
        let user_message = format!("{}\n\n{}", data, instruction);
        let cache_key_hash =
            generate_cache_key(&saju_result.pillars, &reading_type, &self.version);

        BuiltPrompt {
            system,
            user_message,
            reading_type,
            version: self.version.clone(),
            cache_key_hash,
        }
    }
}

// ---------------------------------------------------------------------------
// Cache key generation
// ---------------------------------------------------------------------------

/// Generate a deterministic cache key from pillars + reading_type + version.
///
/// Uses SHA-256 to produce a fixed-length hash. The key format is:
/// `saju:reading:<hex_hash>`
///
/// This ensures that:
/// - Same inputs always produce the same key (deterministic)
/// - Different reading types produce different keys
/// - Different versions produce different keys
/// - Different pillar configurations produce different keys
fn generate_cache_key(pillars: &FourPillars, reading_type: &ReadingType, version: &str) -> String {
    let input = format!("{:?}:{:?}:{}", pillars, reading_type, version);
    let hash = Sha256::digest(input.as_bytes());
    format!("saju:reading:{:x}", hash)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::hidden_stems::hidden_stems;
    use crate::analysis::types::{
        DayMasterStrength, FiveElementBalance, HiddenStemsAnalysis, SajuAnalysis, TenGod,
        TenGodAnalysis,
    };
    use crate::calendar::types::{
        EarthlyBranch, FiveElement, FourPillars, GanZhi, HeavenlyStem, LunarDate, SajuResult,
    };
    use chrono::NaiveDate;

    fn test_saju_result() -> SajuResult {
        SajuResult {
            pillars: FourPillars {
                year: GanZhi {
                    stem: HeavenlyStem::Gyeong,
                    branch: EarthlyBranch::O,
                },
                month: GanZhi {
                    stem: HeavenlyStem::Gi,
                    branch: EarthlyBranch::Myo,
                },
                day: GanZhi {
                    stem: HeavenlyStem::Im,
                    branch: EarthlyBranch::O,
                },
                hour: Some(GanZhi {
                    stem: HeavenlyStem::Mu,
                    branch: EarthlyBranch::Sin,
                }),
            },
            lunar_date: LunarDate {
                year: 1990,
                month: 2,
                day: 19,
                is_leap_month: false,
            },
            solar_date: NaiveDate::from_ymd_opt(1990, 3, 15).unwrap(),
            birth_time: Some(chrono::NaiveTime::from_hms_opt(14, 30, 0).unwrap()),
            timezone_note: "KST(UTC+9)".to_string(),
        }
    }

    fn test_analysis() -> SajuAnalysis {
        SajuAnalysis {
            ten_gods: TenGodAnalysis {
                year_stem: TenGod::PyeonIn,
                month_stem: TenGod::JeongGwan,
                day_stem: TenGod::BiGyeon,
                hour_stem: Some(TenGod::PyeonGwan),
            },
            element_balance: FiveElementBalance {
                wood: 1,
                fire: 3,
                earth: 2,
                metal: 1,
                water: 1,
                total: 8,
                dominant: FiveElement::Fire,
                deficient: FiveElement::Wood,
            },
            day_master_strength: DayMasterStrength {
                is_strong: false,
                supporting_count: 1,
                weakening_count: 5,
                month_support: false,
            },
            hidden_stems: HiddenStemsAnalysis {
                year: hidden_stems(EarthlyBranch::O).to_vec(),
                month: hidden_stems(EarthlyBranch::Myo).to_vec(),
                day: hidden_stems(EarthlyBranch::O).to_vec(),
                hour: Some(hidden_stems(EarthlyBranch::Sin).to_vec()),
            },
        }
    }

    #[test]
    fn build_produces_non_empty_prompt() {
        let builder = PromptBuilder::new("v1.0");
        let result = test_saju_result();
        let analysis = test_analysis();
        let prompt = builder.build(ReadingType::Basic, &result, &analysis);

        assert!(!prompt.system.is_empty(), "System prompt must not be empty");
        assert!(
            !prompt.user_message.is_empty(),
            "User message must not be empty"
        );
    }

    #[test]
    fn user_message_contains_data_and_instruction() {
        let builder = PromptBuilder::new("v1.0");
        let result = test_saju_result();
        let analysis = test_analysis();
        let prompt = builder.build(ReadingType::Basic, &result, &analysis);

        // Data section marker
        assert!(
            prompt.user_message.contains("만세력 엔진 계산 완료"),
            "User message must contain data section"
        );
        // Instruction section marker
        assert!(
            prompt.user_message.contains("해석 요청"),
            "User message must contain instruction section"
        );
    }

    #[test]
    fn system_contains_anti_hallucination() {
        let builder = PromptBuilder::new("v1.0");
        let result = test_saju_result();
        let analysis = test_analysis();
        let prompt = builder.build(ReadingType::Basic, &result, &analysis);

        assert!(
            prompt.system.contains("사주 계산을 직접 수행하지 마세요"),
            "System prompt must contain anti-hallucination directive"
        );
    }

    #[test]
    fn cache_key_changes_with_reading_type() {
        let builder = PromptBuilder::new("v1.0");
        let result = test_saju_result();
        let analysis = test_analysis();

        let basic = builder.build(ReadingType::Basic, &result, &analysis);
        let personality = builder.build(ReadingType::Personality, &result, &analysis);

        assert_ne!(
            basic.cache_key_hash, personality.cache_key_hash,
            "Different reading types must produce different cache keys"
        );
    }

    #[test]
    fn cache_key_changes_with_version() {
        let builder_v1 = PromptBuilder::new("v1.0");
        let builder_v2 = PromptBuilder::new("v2.0");
        let result = test_saju_result();
        let analysis = test_analysis();

        let prompt_v1 = builder_v1.build(ReadingType::Basic, &result, &analysis);
        let prompt_v2 = builder_v2.build(ReadingType::Basic, &result, &analysis);

        assert_ne!(
            prompt_v1.cache_key_hash, prompt_v2.cache_key_hash,
            "Different versions must produce different cache keys"
        );
    }

    #[test]
    fn cache_key_is_deterministic() {
        let builder = PromptBuilder::new("v1.0");
        let result = test_saju_result();
        let analysis = test_analysis();

        let prompt1 = builder.build(ReadingType::Basic, &result, &analysis);
        let prompt2 = builder.build(ReadingType::Basic, &result, &analysis);

        assert_eq!(
            prompt1.cache_key_hash, prompt2.cache_key_hash,
            "Same inputs must produce the same cache key"
        );
    }

    #[test]
    fn cache_key_has_correct_prefix() {
        let builder = PromptBuilder::new("v1.0");
        let result = test_saju_result();
        let analysis = test_analysis();
        let prompt = builder.build(ReadingType::Basic, &result, &analysis);

        assert!(
            prompt.cache_key_hash.starts_with("saju:reading:"),
            "Cache key must start with 'saju:reading:' prefix"
        );
    }

    #[test]
    fn prompt_version_is_preserved() {
        let builder = PromptBuilder::new("v1.0");
        let result = test_saju_result();
        let analysis = test_analysis();
        let prompt = builder.build(ReadingType::Basic, &result, &analysis);

        assert_eq!(prompt.version, "v1.0");
    }

    #[test]
    fn prompt_reading_type_is_preserved() {
        let builder = PromptBuilder::new("v1.0");
        let result = test_saju_result();
        let analysis = test_analysis();
        let prompt = builder.build(ReadingType::Aptitude, &result, &analysis);

        assert_eq!(prompt.reading_type, ReadingType::Aptitude);
    }
}
