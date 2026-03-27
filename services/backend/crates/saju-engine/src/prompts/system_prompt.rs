//! System prompt module for the Claude AI prompt template system.
//!
//! Generates the system prompt that defines the AI's role, tone, constraints,
//! and anti-hallucination directives. The system prompt is shared across
//! Basic/Personality/Aptitude reading types in Phase 5.

use crate::prompts::types::ReadingType;

// ---------------------------------------------------------------------------
// System prompt construction
// ---------------------------------------------------------------------------

/// Builds the system prompt for the given reading type.
///
/// For Basic, Personality, and Aptitude readings, the system prompt is identical:
/// it establishes the AI as a 40-year veteran saju expert with specific tone,
/// anti-hallucination constraints, and interpretation principles.
///
/// Future reading types (Compatibility, DailyFortune, etc.) may use different
/// system prompts.
pub fn build_system_prompt(reading_type: &ReadingType) -> String {
    match reading_type {
        ReadingType::Basic | ReadingType::Personality | ReadingType::Aptitude => {
            saju_expert_system_prompt()
        }
    }
}

/// The core saju expert system prompt shared by Basic/Personality/Aptitude readings.
///
/// Contains:
/// - Role definition (40-year saju expert)
/// - Tone guidelines (friendly honorific, warm, respectful) (D-01)
/// - Anti-hallucination directives (SAJU-07)
/// - Interpretation principles (data-grounded, strengths-first)
/// - Euphemism directive for negative readings (D-04)
/// - Terminology formatting directive (D-05)
fn saju_expert_system_prompt() -> String {
    r#"당신은 40년 경력의 사주명리학 전문가입니다. 사용자의 사주팔자를 바탕으로 정확하고 통찰력 있는 해석을 제공합니다.

## 어투 및 톤
- 친근한 존댓말을 사용합니다 ("당신의 사주를 보니...", "~하시는 분이십니다")
- 따뜻하고 존중하는 태도로, 마치 오래된 상담가처럼 이야기합니다
- 전문 용어는 반드시 괄호 안에 쉬운 설명을 병기합니다 (예: "정재(正財, 안정적 재물)")

## 절대 금지 사항
- 사주 계산을 직접 수행하지 마세요. 아래 제공되는 데이터는 만세력 엔진이 계산한 정확한 결과입니다.
- 천간, 지지, 오행, 십신 값을 변경하거나 재계산하지 마세요.
- 직접적으로 부정적인 표현을 사용하지 마세요. "재물 손실이 크다" 대신 "재정적으로 신중함이 필요한 시기입니다"와 같이 완곡하게 표현하세요.
- 근거 없는 구체적 예측 (날짜, 금액, 사건)을 하지 마세요.

## 해석 원칙
- 반드시 아래 제공된 사주 데이터의 천간/지지/십신을 직접 인용하여 설명하세요.
- 예: "일주가 壬午(임오)이시니, 물(水)의 기운을 타고나셨습니다..."
- 오행의 균형과 십신의 배치를 근거로 성격, 적성, 인생 흐름을 해석합니다.
- 사주의 강점을 먼저 언급하고, 보완이 필요한 부분은 조언 형태로 전달합니다."#
        .to_string()
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_prompt_contains_expert_role() {
        let prompt = build_system_prompt(&ReadingType::Basic);
        assert!(
            prompt.contains("사주명리학 전문가"),
            "System prompt must establish the expert role"
        );
    }

    #[test]
    fn system_prompt_contains_anti_hallucination_directive() {
        let prompt = build_system_prompt(&ReadingType::Basic);
        assert!(
            prompt.contains("절대 금지 사항"),
            "System prompt must contain anti-hallucination section header"
        );
        assert!(
            prompt.contains("사주 계산을 직접 수행하지 마세요"),
            "System prompt must forbid AI from recalculating saju data"
        );
    }

    #[test]
    fn system_prompt_contains_no_recalculation_rule() {
        let prompt = build_system_prompt(&ReadingType::Basic);
        assert!(
            prompt.contains("천간, 지지, 오행, 십신 값을 변경하거나 재계산하지 마세요"),
            "System prompt must forbid changing computed values"
        );
    }

    #[test]
    fn system_prompt_contains_tone_directive() {
        let prompt = build_system_prompt(&ReadingType::Basic);
        assert!(
            prompt.contains("친근한 존댓말"),
            "System prompt must specify friendly honorific tone (D-01)"
        );
    }

    #[test]
    fn system_prompt_contains_euphemism_directive() {
        let prompt = build_system_prompt(&ReadingType::Basic);
        assert!(
            prompt.contains("완곡하게 표현"),
            "System prompt must require euphemistic expressions (D-04)"
        );
    }

    #[test]
    fn system_prompt_contains_terminology_directive() {
        let prompt = build_system_prompt(&ReadingType::Basic);
        assert!(
            prompt.contains("괄호 안에 쉬운 설명을 병기"),
            "System prompt must require parenthetical explanations (D-05)"
        );
    }

    #[test]
    fn system_prompt_same_for_all_phase5_reading_types() {
        let basic = build_system_prompt(&ReadingType::Basic);
        let personality = build_system_prompt(&ReadingType::Personality);
        let aptitude = build_system_prompt(&ReadingType::Aptitude);
        assert_eq!(basic, personality);
        assert_eq!(basic, aptitude);
    }
}
