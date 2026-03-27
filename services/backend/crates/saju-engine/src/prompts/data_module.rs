//! Saju data injection module for the prompt template system.
//!
//! Formats computed saju data (pillars, elements, ten gods, hidden stems)
//! as structured Korean text tables that the AI can reference directly.
//! The data section includes an anti-hallucination anchor reminding the AI
//! that this data comes from the manseryeok engine and must not be modified.

use chrono::{Datelike, Timelike};

use crate::analysis::types::{
    DayMasterStrength, FiveElementBalance, HiddenStemsAnalysis, SajuAnalysis, TenGod,
    TenGodAnalysis,
};
use crate::calendar::types::{
    EarthlyBranch, FiveElement, FourPillars, HeavenlyStem, SajuResult,
};

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

/// Build the data section of the prompt from computed saju results.
///
/// The output is a structured Korean text block containing:
/// - Birth date/time information
/// - Four pillars table (시주/일주/월주/년주 in traditional right-to-left order)
/// - Five element balance summary
/// - Day master analysis
/// - Hidden stems (지장간) for each branch
///
/// The section is anchored with an anti-hallucination directive:
/// "만세력 엔진 계산 완료 - 이 데이터만 기반으로 해석하세요"
pub fn build_data_section(saju_result: &SajuResult, analysis: &SajuAnalysis) -> String {
    let mut sections = Vec::new();

    // Header with anti-hallucination anchor
    sections.push(
        "## 사주팔자 분석 데이터 (만세력 엔진 계산 완료 - 이 데이터만 기반으로 해석하세요)"
            .to_string(),
    );

    // Birth date/time info
    sections.push(format_birth_info(saju_result));

    // Four pillars table
    sections.push(format_pillars_table(&saju_result.pillars, &analysis.ten_gods));

    // Five element balance
    sections.push(format_element_balance(&analysis.element_balance));

    // Day master analysis
    sections.push(format_day_master(
        &saju_result.pillars,
        &analysis.day_master_strength,
    ));

    // Hidden stems
    sections.push(format_hidden_stems_section(
        &saju_result.pillars,
        &analysis.hidden_stems,
    ));

    sections.join("\n\n")
}

// ---------------------------------------------------------------------------
// Formatting helpers (pub for unit testing)
// ---------------------------------------------------------------------------

/// Format a heavenly stem as "한자(한글/오행)" triplet.
///
/// Example: Gap -> "甲(갑/목)"
pub fn format_stem(stem: &HeavenlyStem) -> String {
    format!(
        "{}({}/{})",
        stem,
        stem.korean_name(),
        stem.element().korean_name()
    )
}

/// Format an earthly branch as "한자(한글/오행)" triplet.
///
/// Example: Ja -> "子(자/수)"
pub fn format_branch(branch: &EarthlyBranch) -> String {
    format!(
        "{}({}/{})",
        branch,
        branch.korean_name(),
        branch.element().korean_name()
    )
}

/// Format a ten god as its Korean name.
///
/// Example: PyeonIn -> "편인"
pub fn format_ten_god(god: &TenGod) -> String {
    god.korean_name().to_string()
}

// ---------------------------------------------------------------------------
// Internal formatting functions
// ---------------------------------------------------------------------------

/// Format birth date/time information.
fn format_birth_info(saju_result: &SajuResult) -> String {
    let solar = saju_result.solar_date;
    let lunar = &saju_result.lunar_date;

    let time_str = match saju_result.birth_time {
        Some(t) => format!(" {}시 {}분", t.hour(), t.minute()),
        None => " (시간 미상)".to_string(),
    };

    format!(
        "생년월일시: 양력 {}년 {}월 {}일{} ({})",
        solar.year(),
        solar.month(),
        solar.day(),
        time_str,
        lunar
    )
}

/// Format the four pillars as a markdown table.
///
/// Traditional order is right-to-left (시주/일주/월주/년주),
/// matching how saju charts are read.
fn format_pillars_table(pillars: &FourPillars, ten_gods: &TenGodAnalysis) -> String {
    let mut lines = Vec::new();

    lines.push("### 사주팔자 (四柱八字)".to_string());

    // Header row
    lines.push("| 구분 | 시주(時柱) | 일주(日柱) | 월주(月柱) | 년주(年柱) |".to_string());
    lines.push("|------|-----------|-----------|-----------|-----------|".to_string());

    // Stem row (천간)
    let hour_stem_str = match pillars.hour {
        Some(h) => format_stem(&h.stem),
        None => "미상".to_string(),
    };
    lines.push(format!(
        "| 천간 | {} | {} | {} | {} |",
        hour_stem_str,
        format_stem(&pillars.day.stem),
        format_stem(&pillars.month.stem),
        format_stem(&pillars.year.stem),
    ));

    // Branch row (지지)
    let hour_branch_str = match pillars.hour {
        Some(h) => format_branch(&h.branch),
        None => "미상".to_string(),
    };
    lines.push(format!(
        "| 지지 | {} | {} | {} | {} |",
        hour_branch_str,
        format_branch(&pillars.day.branch),
        format_branch(&pillars.month.branch),
        format_branch(&pillars.year.branch),
    ));

    // Ten gods row (십신)
    let hour_god_str = match &ten_gods.hour_stem {
        Some(g) => format_ten_god(g),
        None => "미상".to_string(),
    };
    lines.push(format!(
        "| 십신 | {} | (본인) | {} | {} |",
        hour_god_str,
        format_ten_god(&ten_gods.month_stem),
        format_ten_god(&ten_gods.year_stem),
    ));

    lines.join("\n")
}

/// Format the five element balance summary.
fn format_element_balance(balance: &FiveElementBalance) -> String {
    let mut lines = Vec::new();

    lines.push("### 오행 분포".to_string());
    lines.push(format!(
        "木(목): {}개 | 火(화): {}개 | 土(토): {}개 | 金(금): {}개 | 水(수): {}개",
        balance.wood, balance.fire, balance.earth, balance.metal, balance.water
    ));

    // Dominant and deficient
    lines.push(format!(
        "가장 많은 오행: {}({}) | 가장 적은 오행: {}({})",
        format_element_hanja(&balance.dominant),
        balance.dominant.korean_name(),
        format_element_hanja(&balance.deficient),
        balance.deficient.korean_name(),
    ));

    lines.join("\n")
}

/// Format element as its Hanja character.
fn format_element_hanja(element: &FiveElement) -> String {
    format!("{element}")
}

/// Format the day master strength analysis.
fn format_day_master(pillars: &FourPillars, strength: &DayMasterStrength) -> String {
    let mut lines = Vec::new();

    let day_stem = &pillars.day.stem;
    let yinyang_str = match day_stem.yinyang() {
        crate::calendar::types::YinYang::Yang => "양(陽)",
        crate::calendar::types::YinYang::Yin => "음(陰)",
    };
    let element = day_stem.element();

    lines.push("### 일간 분석".to_string());
    lines.push(format!(
        "일간: {}{}({}{}) - {}의 {} 기운",
        day_stem,
        element,
        day_stem.korean_name(),
        element.korean_name(),
        yinyang_str,
        element.korean_name(),
    ));

    let strength_str = if strength.is_strong { "신강" } else { "신약" };
    lines.push(format!(
        "신강/신약: {} (일간을 돕는 힘 {}개, 약화하는 힘 {}개)",
        strength_str, strength.supporting_count, strength.weakening_count
    ));

    let month_support_str = if strength.month_support {
        "있음".to_string()
    } else {
        let month_branch = &pillars.month.branch;
        format!(
            "없음 ({}은 {}으로 {}를 설기)",
            month_branch,
            month_branch.element().korean_name(),
            element.korean_name()
        )
    };
    lines.push(format!("월지 지원: {}", month_support_str));

    lines.join("\n")
}

/// Format hidden stems for all four pillar branches.
fn format_hidden_stems_section(
    pillars: &FourPillars,
    hidden: &HiddenStemsAnalysis,
) -> String {
    let mut lines = Vec::new();

    lines.push("### 지장간 (숨은 기운)".to_string());

    // Year branch
    lines.push(format!(
        "년지 {}: {}",
        pillars.year.branch,
        format_hidden_stem_list(&hidden.year)
    ));

    // Month branch
    lines.push(format!(
        "월지 {}: {}",
        pillars.month.branch,
        format_hidden_stem_list(&hidden.month)
    ));

    // Day branch
    lines.push(format!(
        "일지 {}: {}",
        pillars.day.branch,
        format_hidden_stem_list(&hidden.day)
    ));

    // Hour branch
    match (&pillars.hour, &hidden.hour) {
        (Some(h), Some(hour_hidden)) => {
            lines.push(format!(
                "시지 {}: {}",
                h.branch,
                format_hidden_stem_list(hour_hidden)
            ));
        }
        _ => {
            lines.push("시지: 미상".to_string());
        }
    }

    lines.join("\n")
}

/// Format a list of hidden stems as comma-separated "한자(한글/오행)" entries.
fn format_hidden_stem_list(stems: &[HeavenlyStem]) -> String {
    stems
        .iter()
        .map(|s| format_stem(s))
        .collect::<Vec<_>>()
        .join(", ")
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

    /// Helper: create a test SajuResult for 1990-03-15 14:30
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

    /// Helper: create a test SajuAnalysis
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
    fn format_stem_gap() {
        assert_eq!(format_stem(&HeavenlyStem::Gap), "甲(갑/목)");
    }

    #[test]
    fn format_stem_im() {
        assert_eq!(format_stem(&HeavenlyStem::Im), "壬(임/수)");
    }

    #[test]
    fn format_branch_ja() {
        assert_eq!(format_branch(&EarthlyBranch::Ja), "子(자/수)");
    }

    #[test]
    fn format_branch_o() {
        assert_eq!(format_branch(&EarthlyBranch::O), "午(오/화)");
    }

    #[test]
    fn format_ten_god_pyeon_in() {
        assert_eq!(format_ten_god(&TenGod::PyeonIn), "편인");
    }

    #[test]
    fn data_section_contains_anti_hallucination_anchor() {
        let result = test_saju_result();
        let analysis = test_analysis();
        let data = build_data_section(&result, &analysis);
        assert!(
            data.contains("만세력 엔진 계산 완료 - 이 데이터만 기반으로 해석하세요"),
            "Data section must contain anti-hallucination anchor"
        );
    }

    #[test]
    fn data_section_contains_table_format() {
        let result = test_saju_result();
        let analysis = test_analysis();
        let data = build_data_section(&result, &analysis);
        assert!(data.contains("|"), "Data section must contain table markers");
        assert!(
            data.contains("----"),
            "Data section must contain table separator"
        );
    }

    #[test]
    fn data_section_contains_pillar_order() {
        let result = test_saju_result();
        let analysis = test_analysis();
        let data = build_data_section(&result, &analysis);
        assert!(
            data.contains("시주(時柱) | 일주(日柱) | 월주(月柱) | 년주(年柱)"),
            "Table must have traditional right-to-left column order"
        );
    }

    #[test]
    fn data_section_contains_pillar_data() {
        let result = test_saju_result();
        let analysis = test_analysis();
        let data = build_data_section(&result, &analysis);
        // Day stem is 壬 (Im)
        assert!(
            data.contains("壬(임/수)"),
            "Data section must contain day stem data"
        );
    }

    #[test]
    fn data_section_contains_element_balance() {
        let result = test_saju_result();
        let analysis = test_analysis();
        let data = build_data_section(&result, &analysis);
        assert!(
            data.contains("오행 분포"),
            "Data section must contain element balance header"
        );
        assert!(
            data.contains("木(목)"),
            "Data section must contain element counts"
        );
    }

    #[test]
    fn data_section_contains_hidden_stems() {
        let result = test_saju_result();
        let analysis = test_analysis();
        let data = build_data_section(&result, &analysis);
        assert!(
            data.contains("지장간"),
            "Data section must contain hidden stems section"
        );
    }

    #[test]
    fn data_section_contains_birth_info() {
        let result = test_saju_result();
        let analysis = test_analysis();
        let data = build_data_section(&result, &analysis);
        assert!(
            data.contains("1990년 3월 15일"),
            "Data section must contain birth date"
        );
        assert!(
            data.contains("14시 30분"),
            "Data section must contain birth time"
        );
    }
}
