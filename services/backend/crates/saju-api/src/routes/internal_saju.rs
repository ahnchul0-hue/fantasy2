//! Internal saju reading endpoints
//!
//! Provides:
//! - GET /manseryeok - 만세력 조회 (computation only, no AI)
//! - GET /reading/stream - SSE streaming saju reading (added in task 3)
//! - POST /reading - Non-streaming saju reading fallback (added in task 3)

use axum::{
    extract::{Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use chrono::{NaiveDate, NaiveTime};
use saju_common::types::{BirthDateTime, CalendarType};
use saju_engine::analysis::{self, SajuAnalysis};
use saju_engine::calendar::types::{FourPillars, HeavenlyStem, SajuResult};
use saju_engine::pillars::calculate_four_pillars;
use serde::{Deserialize, Serialize};

use crate::AppState;

// ---------------------------------------------------------------------------
// Error response type
// ---------------------------------------------------------------------------

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

fn bad_request(msg: impl Into<String>) -> (StatusCode, Json<ErrorResponse>) {
    let msg = msg.into();
    (
        StatusCode::BAD_REQUEST,
        Json(ErrorResponse {
            error: "bad_request".to_string(),
            message: msg,
        }),
    )
}

fn internal_error(msg: impl Into<String>) -> (StatusCode, Json<ErrorResponse>) {
    let msg = msg.into();
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ErrorResponse {
            error: "internal".to_string(),
            message: msg,
        }),
    )
}

// ---------------------------------------------------------------------------
// Request / Response types for 만세력 조회
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct ManseryeokRequest {
    /// Birth date in "YYYY-MM-DD" format
    pub birth_date: String,
    /// Birth time in "HH:MM" format (optional)
    pub birth_time: Option<String>,
    /// Calendar type: "solar" or "lunar"
    pub calendar_type: String,
    /// Whether the lunar month is a leap month
    pub is_leap_month: Option<bool>,
    /// Gender: "male" or "female" (optional, for future 대운 direction)
    pub gender: Option<String>,
}

#[derive(Serialize, Clone)]
pub struct ManseryeokResponse {
    pub pillars: PillarsJson,
    pub analysis: AnalysisJson,
    pub lunar_date: LunarDateJson,
    pub solar_date: String,
    pub birth_time: Option<String>,
    pub timezone_note: String,
}

#[derive(Serialize, Clone)]
pub struct PillarsJson {
    pub year: PillarJson,
    pub month: PillarJson,
    pub day: PillarJson,
    pub hour: Option<PillarJson>,
}

#[derive(Serialize, Clone)]
pub struct PillarJson {
    pub stem_hanja: String,
    pub stem_korean: String,
    pub stem_element: String,
    pub branch_hanja: String,
    pub branch_korean: String,
    pub branch_element: String,
    pub ten_god: Option<String>,
    pub hidden_stems: Vec<HiddenStemJson>,
}

#[derive(Serialize, Clone)]
pub struct HiddenStemJson {
    pub hanja: String,
    pub korean: String,
    pub element: String,
}

#[derive(Serialize, Clone)]
pub struct AnalysisJson {
    pub element_balance: ElementBalanceJson,
    pub day_master_strength: DayMasterStrengthJson,
}

#[derive(Serialize, Clone)]
pub struct ElementBalanceJson {
    pub wood: u8,
    pub fire: u8,
    pub earth: u8,
    pub metal: u8,
    pub water: u8,
    pub total: u8,
    pub dominant: String,
    pub deficient: String,
}

#[derive(Serialize, Clone)]
pub struct DayMasterStrengthJson {
    pub is_strong: bool,
    pub supporting_count: u8,
    pub weakening_count: u8,
    pub month_support: bool,
}

#[derive(Serialize, Clone)]
pub struct LunarDateJson {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub is_leap_month: bool,
}

// ---------------------------------------------------------------------------
// Input parsing helpers
// ---------------------------------------------------------------------------

/// Parse the request into a BirthDateTime, returning a user-friendly error on failure.
fn parse_birth_input(
    params: &ManseryeokRequest,
) -> Result<BirthDateTime, (StatusCode, Json<ErrorResponse>)> {
    let date = NaiveDate::parse_from_str(&params.birth_date, "%Y-%m-%d")
        .map_err(|_| bad_request("Invalid birth_date format. Expected YYYY-MM-DD"))?;

    let time = match &params.birth_time {
        Some(t) => {
            let parsed = NaiveTime::parse_from_str(t, "%H:%M")
                .map_err(|_| bad_request("Invalid birth_time format. Expected HH:MM"))?;
            Some(parsed)
        }
        None => None,
    };

    let calendar_type = match params.calendar_type.as_str() {
        "solar" => CalendarType::Solar,
        "lunar" => CalendarType::Lunar {
            is_leap_month: params.is_leap_month.unwrap_or(false),
        },
        other => {
            return Err(bad_request(format!(
                "Invalid calendar_type '{}'. Expected 'solar' or 'lunar'",
                other
            )));
        }
    };

    Ok(BirthDateTime {
        date,
        time,
        calendar_type,
    })
}

// ---------------------------------------------------------------------------
// Conversion helpers: engine types -> JSON response types
// ---------------------------------------------------------------------------

fn stem_hanja(stem: HeavenlyStem) -> String {
    format!("{}", stem) // Display impl gives hanja (e.g. "甲")
}

fn stem_korean(stem: HeavenlyStem) -> String {
    stem.korean_name().to_string()
}

fn stem_element(stem: HeavenlyStem) -> String {
    stem.element().korean_name().to_string()
}

fn build_hidden_stems_json(stems: &[HeavenlyStem]) -> Vec<HiddenStemJson> {
    stems
        .iter()
        .map(|s| HiddenStemJson {
            hanja: stem_hanja(*s),
            korean: stem_korean(*s),
            element: stem_element(*s),
        })
        .collect()
}

fn build_pillars_json(pillars: &FourPillars, analysis: &SajuAnalysis) -> PillarsJson {
    let hidden = &analysis.hidden_stems;
    let ten_gods = &analysis.ten_gods;

    PillarsJson {
        year: PillarJson {
            stem_hanja: stem_hanja(pillars.year.stem),
            stem_korean: stem_korean(pillars.year.stem),
            stem_element: stem_element(pillars.year.stem),
            branch_hanja: format!("{}", pillars.year.branch),
            branch_korean: pillars.year.branch.korean_name().to_string(),
            branch_element: pillars.year.branch.element().korean_name().to_string(),
            ten_god: Some(ten_gods.year_stem.korean_name().to_string()),
            hidden_stems: build_hidden_stems_json(&hidden.year),
        },
        month: PillarJson {
            stem_hanja: stem_hanja(pillars.month.stem),
            stem_korean: stem_korean(pillars.month.stem),
            stem_element: stem_element(pillars.month.stem),
            branch_hanja: format!("{}", pillars.month.branch),
            branch_korean: pillars.month.branch.korean_name().to_string(),
            branch_element: pillars.month.branch.element().korean_name().to_string(),
            ten_god: Some(ten_gods.month_stem.korean_name().to_string()),
            hidden_stems: build_hidden_stems_json(&hidden.month),
        },
        day: PillarJson {
            stem_hanja: stem_hanja(pillars.day.stem),
            stem_korean: stem_korean(pillars.day.stem),
            stem_element: stem_element(pillars.day.stem),
            branch_hanja: format!("{}", pillars.day.branch),
            branch_korean: pillars.day.branch.korean_name().to_string(),
            branch_element: pillars.day.branch.element().korean_name().to_string(),
            ten_god: None, // Day stem is always BiGyeon (self), convention: None
            hidden_stems: build_hidden_stems_json(&hidden.day),
        },
        hour: pillars.hour.map(|h| PillarJson {
            stem_hanja: stem_hanja(h.stem),
            stem_korean: stem_korean(h.stem),
            stem_element: stem_element(h.stem),
            branch_hanja: format!("{}", h.branch),
            branch_korean: h.branch.korean_name().to_string(),
            branch_element: h.branch.element().korean_name().to_string(),
            ten_god: ten_gods.hour_stem.map(|tg| tg.korean_name().to_string()),
            hidden_stems: hidden
                .hour
                .as_ref()
                .map(|hs| build_hidden_stems_json(hs))
                .unwrap_or_default(),
        }),
    }
}

fn build_analysis_json(analysis: &SajuAnalysis) -> AnalysisJson {
    AnalysisJson {
        element_balance: ElementBalanceJson {
            wood: analysis.element_balance.wood,
            fire: analysis.element_balance.fire,
            earth: analysis.element_balance.earth,
            metal: analysis.element_balance.metal,
            water: analysis.element_balance.water,
            total: analysis.element_balance.total,
            dominant: analysis.element_balance.dominant.korean_name().to_string(),
            deficient: analysis.element_balance.deficient.korean_name().to_string(),
        },
        day_master_strength: DayMasterStrengthJson {
            is_strong: analysis.day_master_strength.is_strong,
            supporting_count: analysis.day_master_strength.supporting_count,
            weakening_count: analysis.day_master_strength.weakening_count,
            month_support: analysis.day_master_strength.month_support,
        },
    }
}

fn build_lunar_date_json(lunar: &saju_engine::calendar::types::LunarDate) -> LunarDateJson {
    LunarDateJson {
        year: lunar.year,
        month: lunar.month,
        day: lunar.day,
        is_leap_month: lunar.is_leap_month,
    }
}

/// Run the full 만세력 computation pipeline: parse -> calculate -> analyze -> format.
fn compute_manseryeok(
    params: &ManseryeokRequest,
) -> Result<(ManseryeokResponse, SajuResult, SajuAnalysis), (StatusCode, Json<ErrorResponse>)> {
    let birth = parse_birth_input(params)?;
    let saju_result =
        calculate_four_pillars(&birth).map_err(|e| bad_request(format!("Calculation error: {e}")))?;
    let saju_analysis = analysis::analyze_saju(&saju_result.pillars);

    let response = ManseryeokResponse {
        pillars: build_pillars_json(&saju_result.pillars, &saju_analysis),
        analysis: build_analysis_json(&saju_analysis),
        lunar_date: build_lunar_date_json(&saju_result.lunar_date),
        solar_date: saju_result.solar_date.format("%Y-%m-%d").to_string(),
        birth_time: saju_result.birth_time.map(|t| t.format("%H:%M").to_string()),
        timezone_note: saju_result.timezone_note.clone(),
    };

    Ok((response, saju_result, saju_analysis))
}

// ---------------------------------------------------------------------------
// GET /manseryeok
// ---------------------------------------------------------------------------

/// GET /internal/saju/manseryeok
///
/// Returns computed 사주 data (pillars, analysis, lunar date) without AI interpretation.
/// This is a pure computation endpoint (SAJU-05).
async fn get_manseryeok(
    Query(params): Query<ManseryeokRequest>,
    State(_state): State<AppState>,
) -> Result<Json<ManseryeokResponse>, (StatusCode, Json<ErrorResponse>)> {
    let (response, _saju_result, _analysis) = compute_manseryeok(&params)?;
    Ok(Json(response))
}

// ---------------------------------------------------------------------------
// Router
// ---------------------------------------------------------------------------

/// Build the internal saju router
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/manseryeok", get(get_manseryeok))
}
