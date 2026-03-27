//! Types for the prompt template system.
//!
//! Defines reading types (기본/성격/적성), prompt module categories,
//! the PromptTemplate structure, and the final BuiltPrompt ready for API submission.

use serde::{Deserialize, Serialize};
use std::fmt;

// ---------------------------------------------------------------------------
// ReadingType (분석 유형)
// ---------------------------------------------------------------------------

/// The type of saju reading to generate a prompt for.
///
/// Each reading type produces different instruction sections while sharing
/// the same system prompt and data injection format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReadingType {
    /// 기본 분석 (성격/적성/인생흐름 종합)
    Basic,
    /// 성격 심화 분석 (SAJU-06)
    Personality,
    /// 적성 심화 분석 (SAJU-06)
    Aptitude,
    // Future: Compatibility, DailyFortune, MonthlyFortune, Consultation
}

impl fmt::Display for ReadingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadingType::Basic => write!(f, "basic"),
            ReadingType::Personality => write!(f, "personality"),
            ReadingType::Aptitude => write!(f, "aptitude"),
        }
    }
}

// ---------------------------------------------------------------------------
// PromptModule (프롬프트 모듈 종류)
// ---------------------------------------------------------------------------

/// Categories of prompt modules that compose a complete prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PromptModule {
    /// 역할 설정, 톤, 금지사항
    System,
    /// 사주 데이터 주입
    Data,
    /// 해석 지침, 분량, 구조
    Instruction,
}

// ---------------------------------------------------------------------------
// PromptTemplate (프롬프트 템플릿)
// ---------------------------------------------------------------------------

/// A prompt template combining all three modules before final assembly.
#[derive(Debug, Clone)]
pub struct PromptTemplate {
    /// The reading type this template is for
    pub reading_type: ReadingType,
    /// Template version for A/B testing (e.g., "v1.0")
    pub version: String,
    /// System prompt content (role, tone, constraints)
    pub system_prompt: String,
    /// Data section content (saju data injection)
    pub data_section: String,
    /// Instruction section content (interpretation guidelines)
    pub instruction_section: String,
}

// ---------------------------------------------------------------------------
// BuiltPrompt (조립 완료된 프롬프트)
// ---------------------------------------------------------------------------

/// A fully assembled prompt ready to send to the Claude API.
///
/// The system field maps to the API `system` parameter, while user_message
/// is the combined data + instruction that goes in the `messages` array.
#[derive(Debug, Clone)]
pub struct BuiltPrompt {
    /// System prompt content (role, tone, anti-hallucination directives)
    pub system: String,
    /// User message combining saju data table + interpretation instructions
    pub user_message: String,
    /// The reading type used
    pub reading_type: ReadingType,
    /// Template version for A/B testing
    pub version: String,
    /// Cache key hash for Redis caching (SHA-256 of pillars + reading_type + version)
    pub cache_key_hash: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_type_display() {
        assert_eq!(format!("{}", ReadingType::Basic), "basic");
        assert_eq!(format!("{}", ReadingType::Personality), "personality");
        assert_eq!(format!("{}", ReadingType::Aptitude), "aptitude");
    }

    #[test]
    fn reading_type_variants_exist() {
        let _basic = ReadingType::Basic;
        let _personality = ReadingType::Personality;
        let _aptitude = ReadingType::Aptitude;
    }

    #[test]
    fn prompt_module_variants() {
        let _system = PromptModule::System;
        let _data = PromptModule::Data;
        let _instruction = PromptModule::Instruction;
    }

    #[test]
    fn built_prompt_has_cache_key_hash() {
        let prompt = BuiltPrompt {
            system: "test system".to_string(),
            user_message: "test user".to_string(),
            reading_type: ReadingType::Basic,
            version: "v1.0".to_string(),
            cache_key_hash: "saju:reading:abc123".to_string(),
        };
        assert!(prompt.cache_key_hash.starts_with("saju:reading:"));
    }
}
