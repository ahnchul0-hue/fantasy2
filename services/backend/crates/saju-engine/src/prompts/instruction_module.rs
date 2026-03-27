//! Instruction module for the prompt template system.
//!
//! Generates reading-type-specific interpretation instructions that tell
//! the AI what to analyze and how to structure its response.
//! The instructions contain NO saju data -- only analysis guidelines.

use crate::prompts::types::ReadingType;

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Build the instruction section for the given reading type.
///
/// Each reading type produces different analysis instructions:
/// - **Basic:** 4-category comprehensive analysis (성격/적성/인생흐름/조언), 7-10 paragraphs
/// - **Personality:** Deep personality analysis, 5-7 paragraphs
/// - **Aptitude:** Deep aptitude/career analysis, 5-7 paragraphs
///
/// Instructions never contain saju data -- they only specify what to analyze
/// and how to structure the output.
pub fn build_instruction(reading_type: &ReadingType) -> String {
    match reading_type {
        ReadingType::Basic => basic_instruction(),
        ReadingType::Personality => personality_instruction(),
        ReadingType::Aptitude => aptitude_instruction(),
    }
}

// ---------------------------------------------------------------------------
// Instruction templates
// ---------------------------------------------------------------------------

/// Basic reading instruction: comprehensive 4-category analysis (SAJU-01, D-03).
///
/// Covers 성격, 적성, 인생흐름, 조언 in order (D-03).
/// Total length: 7-10 paragraphs (D-02).
fn basic_instruction() -> String {
    r#"## 해석 요청: 기본 사주 분석

위 사주 데이터를 바탕으로 다음 항목을 순서대로 분석해 주세요:

### 1. 성격 분석 (2-3 단락)
- 일간의 오행 특성에서 출발하여 기본 성격을 설명하세요
- 십신 배치가 성격에 미치는 영향을 설명하세요
- 오행 균형/불균형이 성격에 미치는 영향을 설명하세요

### 2. 적성 및 직업 분석 (2-3 단락)
- 십신 배치를 기반으로 적합한 분야와 직업군을 제시하세요
- 식신/상관이 강하면 창의적 분야, 정재/편재가 강하면 재무/사업 등
- 구체적인 직업 예시를 3-5개 제시하세요

### 3. 인생 흐름 분석 (2-3 단락)
- 오행의 상생상극 관계에서 인생의 큰 흐름을 설명하세요
- 주의해야 할 시기와 기회가 올 시기를 일반적으로 안내하세요
- 구체적 연도 예측은 하지 마세요

### 4. 종합 조언 (1-2 단락)
- 사주의 강점을 살리는 방향으로 조언하세요
- 보완이 필요한 부분은 긍정적 관점에서 안내하세요

총 분량: 7-10 단락, 한국어로 작성하세요."#
        .to_string()
}

/// Personality deep-dive instruction (SAJU-06).
fn personality_instruction() -> String {
    r#"## 해석 요청: 성격 심화 분석

위 사주 데이터를 바탕으로 성격을 심층 분석해 주세요:
- 일간의 본질적 성격 (오행 기반)
- 대인관계 스타일 (십신 관계 기반)
- 감정 패턴과 내면 성향
- 강점과 보완점

총 분량: 5-7 단락, 한국어로 작성하세요."#
        .to_string()
}

/// Aptitude deep-dive instruction (SAJU-06).
fn aptitude_instruction() -> String {
    r#"## 해석 요청: 적성 심화 분석

위 사주 데이터를 바탕으로 적성과 직업을 심층 분석해 주세요:
- 타고난 재능과 역량 (십신 배치 기반)
- 적합한 업종과 직종 (구체적 예시 5-8개)
- 업무 스타일과 성공 전략
- 주의할 직업적 함정

총 분량: 5-7 단락, 한국어로 작성하세요."#
        .to_string()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_instruction_contains_all_four_categories() {
        let inst = build_instruction(&ReadingType::Basic);
        assert!(inst.contains("성격 분석"), "Must contain 성격 분석 category");
        assert!(
            inst.contains("적성 및 직업 분석"),
            "Must contain 적성 category"
        );
        assert!(
            inst.contains("인생 흐름 분석"),
            "Must contain 인생 흐름 category"
        );
        assert!(inst.contains("종합 조언"), "Must contain 조언 category");
    }

    #[test]
    fn basic_instruction_specifies_paragraph_count() {
        let inst = build_instruction(&ReadingType::Basic);
        assert!(
            inst.contains("7-10 단락"),
            "Basic instruction must specify 7-10 paragraphs (D-02)"
        );
    }

    #[test]
    fn personality_instruction_contains_deep_analysis() {
        let inst = build_instruction(&ReadingType::Personality);
        assert!(
            inst.contains("성격 심화 분석"),
            "Personality instruction must indicate deep analysis"
        );
        assert!(
            inst.contains("5-7 단락"),
            "Personality instruction must specify paragraph count"
        );
    }

    #[test]
    fn aptitude_instruction_contains_deep_analysis() {
        let inst = build_instruction(&ReadingType::Aptitude);
        assert!(
            inst.contains("적성 심화 분석"),
            "Aptitude instruction must indicate deep analysis"
        );
        assert!(
            inst.contains("5-8개"),
            "Aptitude instruction must request 5-8 career examples"
        );
    }

    #[test]
    fn instructions_contain_no_saju_data() {
        // Instructions must not contain any specific saju data (separation of concerns)
        for reading_type in &[
            ReadingType::Basic,
            ReadingType::Personality,
            ReadingType::Aptitude,
        ] {
            let inst = build_instruction(reading_type);
            assert!(
                !inst.contains("甲"),
                "Instruction must not contain specific heavenly stems"
            );
            assert!(
                !inst.contains("子"),
                "Instruction must not contain specific earthly branches"
            );
        }
    }

    #[test]
    fn basic_instruction_forbids_specific_year_prediction() {
        let inst = build_instruction(&ReadingType::Basic);
        assert!(
            inst.contains("구체적 연도 예측은 하지 마세요"),
            "Basic instruction must forbid specific year predictions"
        );
    }
}
