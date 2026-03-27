//! AI response validation against computed saju data.
//!
//! Ensures that AI-generated interpretations reference the user's actual
//! 사주 data -- specifically their 일간 (day stem) and other pillar stems.
//! This is a key anti-hallucination measure (SAJU-07).
//!
//! # Validation Rules
//! - **PASS**: Day stem referenced (한자 or 한글) AND at least 2 other pillar stems referenced
//! - **WARN**: Day stem referenced but few other references
//! - **FAIL**: Day stem not referenced, or contradictory element claims detected

use crate::calendar::types::{FiveElement, FourPillars, HeavenlyStem};

// ---------------------------------------------------------------------------
// ValidationResult
// ---------------------------------------------------------------------------

/// Result of validating an AI response against a user's saju pillars.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    /// Whether the response passes validation.
    pub is_valid: bool,
    /// Heavenly stem references found in the response (한자 or 한글).
    pub stem_references_found: Vec<String>,
    /// Five element references found in the response (한자 or 한글).
    pub element_references_found: Vec<String>,
    /// Warnings for borderline issues.
    pub warnings: Vec<String>,
}

// ---------------------------------------------------------------------------
// Stem / Element lookup tables
// ---------------------------------------------------------------------------

/// (HeavenlyStem variant, 한자, 한글)
const STEM_TABLE: [(HeavenlyStem, &str, &str); 10] = [
    (HeavenlyStem::Gap, "甲", "갑"),
    (HeavenlyStem::Eul, "乙", "을"),
    (HeavenlyStem::Byeong, "丙", "병"),
    (HeavenlyStem::Jeong, "丁", "정"),
    (HeavenlyStem::Mu, "戊", "무"),
    (HeavenlyStem::Gi, "己", "기"),
    (HeavenlyStem::Gyeong, "庚", "경"),
    (HeavenlyStem::Sin, "辛", "신"),
    (HeavenlyStem::Im, "壬", "임"),
    (HeavenlyStem::Gye, "癸", "계"),
];

/// (FiveElement variant, 한자, 한글)
const ELEMENT_TABLE: [(FiveElement, &str, &str); 5] = [
    (FiveElement::Wood, "木", "목"),
    (FiveElement::Fire, "火", "화"),
    (FiveElement::Earth, "土", "토"),
    (FiveElement::Metal, "金", "금"),
    (FiveElement::Water, "水", "수"),
];

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Validate an AI response against the user's computed four pillars.
///
/// Checks that the response references the user's actual 천간/지지/오행 data.
/// At minimum, the 일간 (day stem) must be referenced for the response to pass.
pub fn validate_response(response_text: &str, pillars: &FourPillars) -> ValidationResult {
    if response_text.trim().is_empty() {
        return ValidationResult {
            is_valid: false,
            stem_references_found: Vec::new(),
            element_references_found: Vec::new(),
            warnings: vec!["Empty response".to_string()],
        };
    }

    // Find all stem references in the text
    let stem_refs = find_stem_references(response_text);
    let element_refs = find_element_references(response_text);

    // Check if day stem is referenced
    let day_stem = pillars.day.stem;
    let day_stem_found = stem_refs.iter().any(|(stem, _)| *stem == day_stem);

    // Collect other pillar stems that are referenced
    let other_stems = [
        pillars.year.stem,
        pillars.month.stem,
    ];
    let hour_stem = pillars.hour.map(|h| h.stem);

    let mut other_refs_count = 0;
    for stem in &other_stems {
        if stem_refs.iter().any(|(s, _)| s == stem) {
            other_refs_count += 1;
        }
    }
    if let Some(hs) = hour_stem {
        if stem_refs.iter().any(|(s, _)| *s == hs) {
            other_refs_count += 1;
        }
    }

    // Check for contradictory claims: day stem's element in the response
    // does not match what was computed
    let day_element = day_stem.element();
    let contradictions = check_contradictions(response_text, day_stem, day_element);

    let mut warnings = Vec::new();

    // Determine validity
    let is_valid = if !day_stem_found {
        warnings.push(format!(
            "Day stem {} ({}) not referenced in response",
            day_stem,
            day_stem.korean_name()
        ));
        false
    } else if !contradictions.is_empty() {
        for c in &contradictions {
            warnings.push(c.clone());
        }
        false
    } else if other_refs_count < 2 {
        warnings.push(format!(
            "Only {} other pillar stems referenced (recommended: 2+)",
            other_refs_count
        ));
        // Still valid if day stem is there, but with warning
        // Per spec: WARN if day stem referenced but few other references
        // We'll treat this as valid with warnings
        true
    } else {
        true
    };

    // Check if response has any saju-specific terms at all
    if stem_refs.is_empty() && element_refs.is_empty() {
        return ValidationResult {
            is_valid: false,
            stem_references_found: Vec::new(),
            element_references_found: Vec::new(),
            warnings: vec!["Response contains no saju-specific terms (no stems or elements referenced)".to_string()],
        };
    }

    ValidationResult {
        is_valid,
        stem_references_found: stem_refs.iter().map(|(_, label)| label.clone()).collect(),
        element_references_found: element_refs.iter().map(|(_, label)| label.clone()).collect(),
        warnings,
    }
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Find all heavenly stem references (한자 or 한글) in the text.
fn find_stem_references(text: &str) -> Vec<(HeavenlyStem, String)> {
    let mut found = Vec::new();
    for (stem, hanja, hangul) in &STEM_TABLE {
        if text.contains(hanja) || text.contains(hangul) {
            let label = format!("{hanja}({hangul})");
            if !found.iter().any(|(s, _)| s == stem) {
                found.push((*stem, label));
            }
        }
    }
    found
}

/// Find all five element references (한자 or 한글) in the text.
fn find_element_references(text: &str) -> Vec<(FiveElement, String)> {
    let mut found = Vec::new();
    for (element, hanja, hangul) in &ELEMENT_TABLE {
        if text.contains(hanja) || text.contains(hangul) {
            let label = format!("{hanja}({hangul})");
            if !found.iter().any(|(e, _)| e == element) {
                found.push((*element, label));
            }
        }
    }
    found
}

/// Check for contradictory claims about the day master's element.
///
/// If the response explicitly pairs a different stem with the day master's
/// element in a way that suggests it IS the day master, that's contradictory.
/// Example: day stem is 壬 (Water), but response says "甲木이 일간" (says Wood stem is day master).
fn check_contradictions(
    text: &str,
    day_stem: HeavenlyStem,
    _day_element: FiveElement,
) -> Vec<String> {
    let mut contradictions = Vec::new();

    // Look for patterns like "X이/가 일간" or "X(Y)의 일간" where X is a stem
    // that is NOT the actual day stem
    let day_master_markers = ["일간", "일주", "일원", "day master", "일간의 주인"];

    for (stem, hanja, hangul) in &STEM_TABLE {
        if *stem == day_stem {
            continue; // skip the actual day stem
        }

        for marker in &day_master_markers {
            // Check patterns: "甲이 일간" or "갑이 일간" or "甲木 일간"
            let hanja_marker = format!("{hanja}{marker}");
            let hangul_marker = format!("{hangul}{marker}");
            let hanja_element_marker = format!("{hanja}{}{marker}", stem.element());
            let hangul_with_marker = format!("{hangul}({hanja}){marker}");

            if text.contains(&hanja_marker)
                || text.contains(&hangul_marker)
                || text.contains(&hanja_element_marker)
                || text.contains(&hangul_with_marker)
            {
                contradictions.push(format!(
                    "Contradictory: response claims {}({}) is the day master, but actual day stem is {}({})",
                    hanja, hangul, day_stem, day_stem.korean_name()
                ));
            }
        }
    }

    contradictions
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calendar::types::{EarthlyBranch, GanZhi};

    /// Create FourPillars with the given day stem for testing.
    fn make_pillars(
        year_stem: HeavenlyStem,
        month_stem: HeavenlyStem,
        day_stem: HeavenlyStem,
        hour_stem: Option<HeavenlyStem>,
    ) -> FourPillars {
        FourPillars {
            year: GanZhi {
                stem: year_stem,
                branch: EarthlyBranch::Ja,
            },
            month: GanZhi {
                stem: month_stem,
                branch: EarthlyBranch::In,
            },
            day: GanZhi {
                stem: day_stem,
                branch: EarthlyBranch::O,
            },
            hour: hour_stem.map(|s| GanZhi {
                stem: s,
                branch: EarthlyBranch::Sul,
            }),
        }
    }

    #[test]
    fn test_valid_response_with_hanja_day_stem() {
        // Day stem is 壬 (Im/Water)
        let pillars = make_pillars(
            HeavenlyStem::Gap,     // year: 甲
            HeavenlyStem::Byeong,  // month: 丙
            HeavenlyStem::Im,      // day: 壬
            Some(HeavenlyStem::Gyeong), // hour: 庚
        );

        let response = "壬水(임수)의 기운이 강하게 흐르고 있습니다. \
            甲木 년주의 영향으로 성장의 기운이 있으며, \
            丙火 월주에서 활발한 에너지를 받고 있습니다. \
            庚金 시주가 壬水를 생해주어 수기가 풍부합니다.";

        let result = validate_response(response, &pillars);
        assert!(result.is_valid, "Expected valid: {:?}", result.warnings);
        assert!(result.stem_references_found.len() >= 4);
    }

    #[test]
    fn test_valid_response_with_all_four_stems() {
        let pillars = make_pillars(
            HeavenlyStem::Gap,
            HeavenlyStem::Byeong,
            HeavenlyStem::Im,
            Some(HeavenlyStem::Gyeong),
        );

        let response = "甲 갑목의 기운과 丙 병화의 열정, 壬 임수의 지혜, 庚 경금의 결단력";

        let result = validate_response(response, &pillars);
        assert!(result.is_valid);
        assert!(result.stem_references_found.len() >= 4);
    }

    #[test]
    fn test_response_missing_day_stem_fails() {
        let pillars = make_pillars(
            HeavenlyStem::Gap,
            HeavenlyStem::Byeong,
            HeavenlyStem::Im, // day: 壬
            None,
        );

        // Response mentions 甲 and 丙 but NOT 壬/임
        let response = "甲木의 기운과 丙火의 열정이 조화를 이루고 있습니다.";

        let result = validate_response(response, &pillars);
        assert!(!result.is_valid);
        assert!(
            result.warnings.iter().any(|w| w.contains("Day stem")),
            "Expected day stem warning: {:?}",
            result.warnings
        );
    }

    #[test]
    fn test_contradictory_day_master_claim_fails() {
        let pillars = make_pillars(
            HeavenlyStem::Gap,
            HeavenlyStem::Byeong,
            HeavenlyStem::Im, // day: 壬
            None,
        );

        // Response incorrectly claims 甲 is the day master
        let response = "壬水의 기운이 있으나 甲木일간의 특성이 강합니다.";

        let result = validate_response(response, &pillars);
        assert!(!result.is_valid);
        assert!(
            result.warnings.iter().any(|w| w.contains("Contradictory")),
            "Expected contradiction warning: {:?}",
            result.warnings
        );
    }

    #[test]
    fn test_korean_only_hangul_references_pass() {
        let pillars = make_pillars(
            HeavenlyStem::Gap,
            HeavenlyStem::Byeong,
            HeavenlyStem::Im, // day: 壬/임
            Some(HeavenlyStem::Gyeong),
        );

        // Response uses only Korean 한글 names
        let response = "임수의 기운이 중심에 있으며, 갑목 년주와 병화 월주, 경금 시주의 조화";

        let result = validate_response(response, &pillars);
        assert!(result.is_valid, "Expected valid: {:?}", result.warnings);
    }

    #[test]
    fn test_empty_response_fails() {
        let pillars = make_pillars(
            HeavenlyStem::Gap,
            HeavenlyStem::Byeong,
            HeavenlyStem::Im,
            None,
        );

        let result = validate_response("", &pillars);
        assert!(!result.is_valid);
        assert!(result.warnings.iter().any(|w| w.contains("Empty")));
    }

    #[test]
    fn test_generic_content_without_saju_terms_fails() {
        let pillars = make_pillars(
            HeavenlyStem::Gap,
            HeavenlyStem::Byeong,
            HeavenlyStem::Im,
            None,
        );

        let response = "오늘은 좋은 날입니다. 행운이 따를 것입니다. 건강에 유의하세요.";

        let result = validate_response(response, &pillars);
        assert!(!result.is_valid);
        assert!(
            result.warnings.iter().any(|w| w.contains("no saju-specific terms")),
            "Expected generic content warning: {:?}",
            result.warnings
        );
    }

    #[test]
    fn test_day_stem_only_passes_with_warning() {
        let pillars = make_pillars(
            HeavenlyStem::Gap,
            HeavenlyStem::Byeong,
            HeavenlyStem::Im, // day: 壬
            None,
        );

        // Only day stem referenced
        let response = "壬水 일간의 특성을 분석합니다.";

        let result = validate_response(response, &pillars);
        // Day stem is referenced -> passes, but with warning about few other refs
        assert!(result.is_valid, "Expected valid with warning: {:?}", result.warnings);
        assert!(
            result.warnings.iter().any(|w| w.contains("other pillar stems")),
            "Expected warning about few refs: {:?}",
            result.warnings
        );
    }
}
