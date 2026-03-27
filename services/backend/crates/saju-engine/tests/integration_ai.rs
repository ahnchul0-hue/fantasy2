//! Integration tests for the full saju analysis + prompt + AI validation pipeline.
//!
//! Tests the complete flow:
//! calculate_four_pillars -> analyze_saju -> PromptBuilder.build -> validate_response
//!
//! No live Claude API calls -- these are deterministic pipeline tests.

use chrono::{NaiveDate, NaiveTime};
use saju_common::types::{BirthDateTime, CalendarType};
use saju_engine::analysis::{self, TenGod};
use saju_engine::ai::validate_response;
use saju_engine::calendar::types::{
    EarthlyBranch, FiveElement, FourPillars, GanZhi, HeavenlyStem,
};
use saju_engine::pillars::calculate_four_pillars;
use saju_engine::prompts::{PromptBuilder, ReadingType};

// ---------------------------------------------------------------------------
// Test helpers
// ---------------------------------------------------------------------------

/// Create a BirthDateTime from simple parameters.
fn make_birth(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> BirthDateTime {
    BirthDateTime {
        date: NaiveDate::from_ymd_opt(year, month, day).unwrap(),
        time: Some(NaiveTime::from_hms_opt(hour, minute, 0).unwrap()),
        calendar_type: CalendarType::Solar,
    }
}

/// Create FourPillars from stem/branch specification.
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

// ===========================================================================
// 1. Full pipeline test (no live Claude call)
// ===========================================================================

#[test]
fn test_full_analysis_pipeline_1990_03_15() {
    // Given: 1990-03-15 14:30 양력
    let birth = make_birth(1990, 3, 15, 14, 30);
    let saju = calculate_four_pillars(&birth).unwrap();
    let analysis = analysis::analyze_saju(&saju.pillars);

    // Then: analysis is fully populated
    assert_eq!(analysis.element_balance.total, 8, "8 elements counted from 4 stems + 4 branches");
    assert!(analysis.hidden_stems.year.len() >= 1, "year has hidden stems");
    assert!(analysis.hidden_stems.month.len() >= 1, "month has hidden stems");
    assert!(analysis.hidden_stems.day.len() >= 1, "day has hidden stems");
    assert!(analysis.hidden_stems.hour.is_some(), "hour hidden stems present");

    // Day stem is always BiGyeon
    assert_eq!(analysis.ten_gods.day_stem, TenGod::BiGyeon, "day stem is always BiGyeon");

    // Build prompt
    let builder = PromptBuilder::new("v1.0");
    let prompt = builder.build(ReadingType::Basic, &saju, &analysis);

    // Prompt contains saju data
    assert!(
        prompt.user_message.contains("만세력 엔진 계산 완료"),
        "User message must contain data section header"
    );
    assert!(
        !prompt.user_message.is_empty(),
        "User message must not be empty"
    );

    // System prompt contains anti-hallucination
    assert!(
        prompt.system.contains("사주 계산을 직접 수행하지 마세요"),
        "System prompt must have anti-hallucination directive"
    );
}

#[test]
fn test_full_pipeline_without_time() {
    // No birth time -> no hour pillar
    let birth = BirthDateTime {
        date: NaiveDate::from_ymd_opt(1985, 7, 20).unwrap(),
        time: None,
        calendar_type: CalendarType::Solar,
    };
    let saju = calculate_four_pillars(&birth).unwrap();
    let analysis = analysis::analyze_saju(&saju.pillars);

    assert!(saju.pillars.hour.is_none());
    assert!(analysis.ten_gods.hour_stem.is_none());
    assert!(analysis.hidden_stems.hour.is_none());
    // Balance should be 6 (3 stems + 3 branches)
    assert_eq!(analysis.element_balance.total, 6);

    // Prompt still builds successfully
    let builder = PromptBuilder::new("v1.0");
    let prompt = builder.build(ReadingType::Personality, &saju, &analysis);
    assert!(!prompt.system.is_empty());
    assert!(!prompt.user_message.is_empty());
}

// ===========================================================================
// 2. Validation test with mock AI response
// ===========================================================================

#[test]
fn test_validation_passes_for_good_response() {
    // 甲子 丙寅 壬午 庚戌
    let pillars = make_pillars(
        HeavenlyStem::Gap, EarthlyBranch::Ja,     // year: 甲子
        HeavenlyStem::Byeong, EarthlyBranch::In,  // month: 丙寅
        HeavenlyStem::Im, EarthlyBranch::O,        // day: 壬午
        Some(HeavenlyStem::Gyeong), Some(EarthlyBranch::Sul), // hour: 庚戌
    );

    let good_response = "당신의 일주가 壬子(임자)이시니, \
        물(水)의 기운을 강하게 타고나셨습니다. \
        년주의 甲木(갑목)은 편인의 기운으로 \
        丙火 월주에서 활발한 에너지를 받고 있습니다. \
        庚金 시주가 壬水를 생해주어 수기가 풍부합니다.";

    let result = validate_response(good_response, &pillars);
    assert!(result.is_valid, "Expected valid: {:?}", result.warnings);
    assert!(result.stem_references_found.len() >= 3, "At least 3 stem refs expected");
}

#[test]
fn test_validation_fails_for_wrong_day_stem() {
    let pillars = make_pillars(
        HeavenlyStem::Gap, EarthlyBranch::Ja,
        HeavenlyStem::Byeong, EarthlyBranch::In,
        HeavenlyStem::Im, EarthlyBranch::O,      // Day stem: 壬 (Im/Water)
        None, None,
    );

    // Response incorrectly claims 甲 is the day master
    let bad_response = "壬水의 기운이 있으나 甲木일간의 특성이 강합니다.";

    let result = validate_response(bad_response, &pillars);
    assert!(
        !result.is_valid || !result.warnings.is_empty(),
        "Expected invalid or warnings for contradictory day stem"
    );
}

#[test]
fn test_validation_fails_for_missing_day_stem() {
    let pillars = make_pillars(
        HeavenlyStem::Gap, EarthlyBranch::Ja,
        HeavenlyStem::Byeong, EarthlyBranch::In,
        HeavenlyStem::Im, EarthlyBranch::O,   // Day stem: 壬
        None, None,
    );

    // Response mentions 甲 and 丙 but NOT 壬/임
    let response = "甲木의 기운과 丙火의 열정이 조화를 이루고 있습니다.";
    let result = validate_response(response, &pillars);
    assert!(!result.is_valid, "Should fail when day stem not referenced");
}

#[test]
fn test_validation_fails_for_empty_response() {
    let pillars = make_pillars(
        HeavenlyStem::Gap, EarthlyBranch::Ja,
        HeavenlyStem::Byeong, EarthlyBranch::In,
        HeavenlyStem::Im, EarthlyBranch::O,
        None, None,
    );

    let result = validate_response("", &pillars);
    assert!(!result.is_valid);
    assert!(result.warnings.iter().any(|w| w.contains("Empty")));
}

#[test]
fn test_validation_fails_for_generic_content() {
    let pillars = make_pillars(
        HeavenlyStem::Gap, EarthlyBranch::Ja,
        HeavenlyStem::Byeong, EarthlyBranch::In,
        HeavenlyStem::Im, EarthlyBranch::O,
        None, None,
    );

    let response = "오늘은 좋은 날입니다. 행운이 따를 것입니다.";
    let result = validate_response(response, &pillars);
    assert!(!result.is_valid, "Generic content without saju terms should fail");
}

// ===========================================================================
// 3. Cache key determinism tests
// ===========================================================================

#[test]
fn test_cache_key_deterministic() {
    let birth = make_birth(1990, 3, 15, 14, 30);
    let saju = calculate_four_pillars(&birth).unwrap();
    let analysis = analysis::analyze_saju(&saju.pillars);

    let builder = PromptBuilder::new("v1.0");
    let prompt1 = builder.build(ReadingType::Basic, &saju, &analysis);
    let prompt2 = builder.build(ReadingType::Basic, &saju, &analysis);
    assert_eq!(
        prompt1.cache_key_hash, prompt2.cache_key_hash,
        "Same inputs must produce the same cache key"
    );
}

#[test]
fn test_cache_key_differs_by_reading_type() {
    let birth = make_birth(1990, 3, 15, 14, 30);
    let saju = calculate_four_pillars(&birth).unwrap();
    let analysis = analysis::analyze_saju(&saju.pillars);

    let builder = PromptBuilder::new("v1.0");
    let basic = builder.build(ReadingType::Basic, &saju, &analysis);
    let personality = builder.build(ReadingType::Personality, &saju, &analysis);
    assert_ne!(
        basic.cache_key_hash, personality.cache_key_hash,
        "Different reading types must produce different cache keys"
    );
}

#[test]
fn test_cache_key_differs_by_version() {
    let birth = make_birth(1990, 3, 15, 14, 30);
    let saju = calculate_four_pillars(&birth).unwrap();
    let analysis = analysis::analyze_saju(&saju.pillars);

    let v1 = PromptBuilder::new("v1.0");
    let v2 = PromptBuilder::new("v2.0");
    let prompt_v1 = v1.build(ReadingType::Basic, &saju, &analysis);
    let prompt_v2 = v2.build(ReadingType::Basic, &saju, &analysis);
    assert_ne!(
        prompt_v1.cache_key_hash, prompt_v2.cache_key_hash,
        "Different versions must produce different cache keys"
    );
}

#[test]
fn test_cache_key_has_correct_prefix() {
    let birth = make_birth(1990, 3, 15, 14, 30);
    let saju = calculate_four_pillars(&birth).unwrap();
    let analysis = analysis::analyze_saju(&saju.pillars);

    let builder = PromptBuilder::new("v1.0");
    let prompt = builder.build(ReadingType::Basic, &saju, &analysis);
    assert!(
        prompt.cache_key_hash.starts_with("saju:reading:"),
        "Cache key must start with 'saju:reading:' prefix"
    );
}

// ===========================================================================
// 4. Analysis correctness tests (cross-validation)
// ===========================================================================

#[test]
fn test_known_saju_gap_ja_byeong_in_im_o_gyeong_sul() {
    // 甲子 丙寅 壬午 庚戌 -- known values
    let pillars = make_pillars(
        HeavenlyStem::Gap, EarthlyBranch::Ja,
        HeavenlyStem::Byeong, EarthlyBranch::In,
        HeavenlyStem::Im, EarthlyBranch::O,
        Some(HeavenlyStem::Gyeong), Some(EarthlyBranch::Sul),
    );

    let analysis = analysis::analyze_saju(&pillars);

    // Day master = 壬 (Water, Yang)
    // Year: 壬 vs 甲 -> IGenerate Wood, same yang = SikSin (식신)
    assert_eq!(analysis.ten_gods.year_stem, TenGod::SikSin);
    // Month: 壬 vs 丙 -> IControl Fire, same yang = PyeonJae (편재)
    assert_eq!(analysis.ten_gods.month_stem, TenGod::PyeonJae);
    // Day: always BiGyeon
    assert_eq!(analysis.ten_gods.day_stem, TenGod::BiGyeon);
    // Hour: 壬 vs 庚 -> GeneratesMe Metal, same yang = PyeonIn (편인)
    assert_eq!(analysis.ten_gods.hour_stem, Some(TenGod::PyeonIn));

    // Element Balance: basic 8 positions
    assert_eq!(analysis.element_balance.wood, 2);
    assert_eq!(analysis.element_balance.fire, 2);
    assert_eq!(analysis.element_balance.earth, 1);
    assert_eq!(analysis.element_balance.metal, 1);
    assert_eq!(analysis.element_balance.water, 2);
    assert_eq!(analysis.element_balance.total, 8);
}

#[test]
fn test_all_wood_saju_element_dominance() {
    // All Wood: 甲寅 乙卯 甲寅 乙卯
    let pillars = make_pillars(
        HeavenlyStem::Gap, EarthlyBranch::In,
        HeavenlyStem::Eul, EarthlyBranch::Myo,
        HeavenlyStem::Gap, EarthlyBranch::In,
        Some(HeavenlyStem::Eul), Some(EarthlyBranch::Myo),
    );

    let analysis = analysis::analyze_saju(&pillars);

    assert_eq!(analysis.element_balance.wood, 8, "All elements should be wood");
    assert_eq!(analysis.element_balance.dominant, FiveElement::Wood);
    assert!(analysis.day_master_strength.is_strong, "All-wood saju should be very strong");
    assert_eq!(analysis.day_master_strength.supporting_count, 3);
    assert_eq!(analysis.day_master_strength.weakening_count, 0);
}

#[test]
fn test_weak_saju_configuration() {
    // Day master = 壬 (Water Yang)
    // Many fire/earth elements weakening water
    // 甲子 丙午 壬午 庚戌
    let pillars = make_pillars(
        HeavenlyStem::Gap, EarthlyBranch::Ja,
        HeavenlyStem::Byeong, EarthlyBranch::O,   // Fire stem + Fire branch
        HeavenlyStem::Im, EarthlyBranch::O,         // Day: Water stem + Fire branch
        Some(HeavenlyStem::Gyeong), Some(EarthlyBranch::Sul), // Metal stem + Earth branch
    );

    let analysis = analysis::analyze_saju(&pillars);

    // 壬 day master with lots of fire -> likely weak
    // Supporting: 庚 (PyeonIn -> supporting), 子 (Water branch -> supports via branch)
    // Weakening: 甲 (SikSin), 丙 (PyeonJae), Fire/Earth branches
    assert!(!analysis.day_master_strength.is_strong, "Water day master surrounded by fire should be weak");
}

#[test]
fn test_prompt_includes_day_stem_data() {
    // Verify the prompt contains the actual day stem information
    let birth = make_birth(1990, 3, 15, 14, 30);
    let saju = calculate_four_pillars(&birth).unwrap();
    let analysis = analysis::analyze_saju(&saju.pillars);

    let builder = PromptBuilder::new("v1.0");
    let prompt = builder.build(ReadingType::Basic, &saju, &analysis);

    // The day stem should appear somewhere in the user message
    let day_stem_str = format!("{}", saju.pillars.day.stem);
    assert!(
        prompt.user_message.contains(&day_stem_str),
        "Prompt must contain day stem hanja '{}'",
        day_stem_str
    );
}

#[test]
fn test_all_three_reading_types_build_successfully() {
    let birth = make_birth(1990, 3, 15, 14, 30);
    let saju = calculate_four_pillars(&birth).unwrap();
    let analysis = analysis::analyze_saju(&saju.pillars);
    let builder = PromptBuilder::new("v1.0");

    for reading_type in [ReadingType::Basic, ReadingType::Personality, ReadingType::Aptitude] {
        let prompt = builder.build(reading_type, &saju, &analysis);
        assert!(!prompt.system.is_empty(), "{reading_type:?} system prompt empty");
        assert!(!prompt.user_message.is_empty(), "{reading_type:?} user message empty");
        assert!(prompt.cache_key_hash.starts_with("saju:reading:"), "{reading_type:?} cache key wrong prefix");
    }
}
