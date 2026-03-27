//! Internal saju reading endpoints
//!
//! Provides:
//! - GET /manseryeok - 만세력 조회 (computation only, no AI)
//! - GET /reading/stream - SSE streaming saju reading
//! - POST /reading - Non-streaming saju reading fallback

use std::convert::Infallible;
use std::time::Duration;

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
    Json, Router,
};
use chrono::{NaiveDate, NaiveTime};
use futures_util::{Stream, StreamExt};
use redis::AsyncCommands;
use saju_common::types::{BirthDateTime, CalendarType};
use saju_engine::ai::{self, ClaudeRequest, SseEvent as ClaudeSseEvent};
use saju_engine::analysis::{self, SajuAnalysis};
use saju_engine::calendar::types::{FourPillars, HeavenlyStem, SajuResult};
use saju_engine::pillars::calculate_four_pillars;
use saju_engine::prompts::{PromptBuilder, ReadingType};
use serde::{Deserialize, Serialize};

use crate::AppState;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Redis cache TTL: 30 days in seconds
const CACHE_TTL_SECS: u64 = 30 * 24 * 60 * 60;

/// Prompt template version for cache key generation
const PROMPT_VERSION: &str = "v1.0";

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

#[allow(dead_code)]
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
    #[allow(dead_code)]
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
// Request / Response types for reading endpoints
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct ReadingRequest {
    /// Birth date in "YYYY-MM-DD" format
    pub birth_date: String,
    /// Birth time in "HH:MM" format (optional)
    pub birth_time: Option<String>,
    /// Calendar type: "solar" or "lunar"
    pub calendar_type: String,
    /// Whether the lunar month is a leap month
    pub is_leap_month: Option<bool>,
    /// Gender: "male" or "female" (optional)
    #[allow(dead_code)]
    pub gender: Option<String>,
    /// Reading type: "basic" | "personality" | "aptitude"
    pub reading_type: String,
}

#[derive(Serialize)]
pub struct ReadingResponse {
    pub saju_data: ManseryeokResponse,
    pub interpretation: String,
    pub reading_type: String,
    pub cached: bool,
}

// ---------------------------------------------------------------------------
// Input parsing helpers
// ---------------------------------------------------------------------------

/// Parse the request into a BirthDateTime, returning a user-friendly error on failure.
fn parse_birth_input(
    birth_date: &str,
    birth_time: &Option<String>,
    calendar_type: &str,
    is_leap_month: Option<bool>,
) -> Result<BirthDateTime, (StatusCode, Json<ErrorResponse>)> {
    let date = NaiveDate::parse_from_str(birth_date, "%Y-%m-%d")
        .map_err(|_| bad_request("Invalid birth_date format. Expected YYYY-MM-DD"))?;

    let time = match birth_time {
        Some(t) => {
            let parsed = NaiveTime::parse_from_str(t, "%H:%M")
                .map_err(|_| bad_request("Invalid birth_time format. Expected HH:MM"))?;
            Some(parsed)
        }
        None => None,
    };

    let cal = match calendar_type {
        "solar" => CalendarType::Solar,
        "lunar" => CalendarType::Lunar {
            is_leap_month: is_leap_month.unwrap_or(false),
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
        calendar_type: cal,
    })
}

/// Parse reading_type string into ReadingType enum.
fn parse_reading_type(s: &str) -> Result<ReadingType, (StatusCode, Json<ErrorResponse>)> {
    match s {
        "basic" => Ok(ReadingType::Basic),
        "personality" => Ok(ReadingType::Personality),
        "aptitude" => Ok(ReadingType::Aptitude),
        other => Err(bad_request(format!(
            "Invalid reading_type '{}'. Expected 'basic', 'personality', or 'aptitude'",
            other
        ))),
    }
}

// ---------------------------------------------------------------------------
// Conversion helpers: engine types -> JSON response types
// ---------------------------------------------------------------------------

fn stem_hanja(stem: HeavenlyStem) -> String {
    format!("{}", stem)
}

fn stem_korean(stem: HeavenlyStem) -> String {
    stem.korean_name().to_string()
}

fn stem_element_str(stem: HeavenlyStem) -> String {
    stem.element().korean_name().to_string()
}

fn build_hidden_stems_json(stems: &[HeavenlyStem]) -> Vec<HiddenStemJson> {
    stems
        .iter()
        .map(|s| HiddenStemJson {
            hanja: stem_hanja(*s),
            korean: stem_korean(*s),
            element: stem_element_str(*s),
        })
        .collect()
}

fn build_pillars_json(pillars: &FourPillars, saju_analysis: &SajuAnalysis) -> PillarsJson {
    let hidden = &saju_analysis.hidden_stems;
    let ten_gods = &saju_analysis.ten_gods;

    PillarsJson {
        year: PillarJson {
            stem_hanja: stem_hanja(pillars.year.stem),
            stem_korean: stem_korean(pillars.year.stem),
            stem_element: stem_element_str(pillars.year.stem),
            branch_hanja: format!("{}", pillars.year.branch),
            branch_korean: pillars.year.branch.korean_name().to_string(),
            branch_element: pillars.year.branch.element().korean_name().to_string(),
            ten_god: Some(ten_gods.year_stem.korean_name().to_string()),
            hidden_stems: build_hidden_stems_json(&hidden.year),
        },
        month: PillarJson {
            stem_hanja: stem_hanja(pillars.month.stem),
            stem_korean: stem_korean(pillars.month.stem),
            stem_element: stem_element_str(pillars.month.stem),
            branch_hanja: format!("{}", pillars.month.branch),
            branch_korean: pillars.month.branch.korean_name().to_string(),
            branch_element: pillars.month.branch.element().korean_name().to_string(),
            ten_god: Some(ten_gods.month_stem.korean_name().to_string()),
            hidden_stems: build_hidden_stems_json(&hidden.month),
        },
        day: PillarJson {
            stem_hanja: stem_hanja(pillars.day.stem),
            stem_korean: stem_korean(pillars.day.stem),
            stem_element: stem_element_str(pillars.day.stem),
            branch_hanja: format!("{}", pillars.day.branch),
            branch_korean: pillars.day.branch.korean_name().to_string(),
            branch_element: pillars.day.branch.element().korean_name().to_string(),
            ten_god: None, // Day stem is always BiGyeon (self)
            hidden_stems: build_hidden_stems_json(&hidden.day),
        },
        hour: pillars.hour.map(|h| PillarJson {
            stem_hanja: stem_hanja(h.stem),
            stem_korean: stem_korean(h.stem),
            stem_element: stem_element_str(h.stem),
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

fn build_analysis_json(saju_analysis: &SajuAnalysis) -> AnalysisJson {
    AnalysisJson {
        element_balance: ElementBalanceJson {
            wood: saju_analysis.element_balance.wood,
            fire: saju_analysis.element_balance.fire,
            earth: saju_analysis.element_balance.earth,
            metal: saju_analysis.element_balance.metal,
            water: saju_analysis.element_balance.water,
            total: saju_analysis.element_balance.total,
            dominant: saju_analysis
                .element_balance
                .dominant
                .korean_name()
                .to_string(),
            deficient: saju_analysis
                .element_balance
                .deficient
                .korean_name()
                .to_string(),
        },
        day_master_strength: DayMasterStrengthJson {
            is_strong: saju_analysis.day_master_strength.is_strong,
            supporting_count: saju_analysis.day_master_strength.supporting_count,
            weakening_count: saju_analysis.day_master_strength.weakening_count,
            month_support: saju_analysis.day_master_strength.month_support,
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
fn compute_manseryeok_from_fields(
    birth_date: &str,
    birth_time: &Option<String>,
    calendar_type: &str,
    is_leap_month: Option<bool>,
) -> Result<(ManseryeokResponse, SajuResult, SajuAnalysis), (StatusCode, Json<ErrorResponse>)> {
    let birth = parse_birth_input(birth_date, birth_time, calendar_type, is_leap_month)?;
    let saju_result = calculate_four_pillars(&birth)
        .map_err(|e| bad_request(format!("Calculation error: {e}")))?;
    let saju_analysis = analysis::analyze_saju(&saju_result.pillars);

    let response = ManseryeokResponse {
        pillars: build_pillars_json(&saju_result.pillars, &saju_analysis),
        analysis: build_analysis_json(&saju_analysis),
        lunar_date: build_lunar_date_json(&saju_result.lunar_date),
        solar_date: saju_result.solar_date.format("%Y-%m-%d").to_string(),
        birth_time: saju_result
            .birth_time
            .map(|t| t.format("%H:%M").to_string()),
        timezone_note: saju_result.timezone_note.clone(),
    };

    Ok((response, saju_result, saju_analysis))
}

// ---------------------------------------------------------------------------
// Redis cache helpers
// ---------------------------------------------------------------------------

/// Try to read a cached reading interpretation from Redis.
async fn cache_get(
    redis_client: &Option<redis::aio::ConnectionManager>,
    cache_key: &str,
) -> Option<String> {
    let mut conn = redis_client.as_ref()?.clone();
    let result: Result<Option<String>, _> = conn.get(cache_key).await;
    match result {
        Ok(val) => val,
        Err(e) => {
            tracing::warn!("Redis GET failed for {}: {}", cache_key, e);
            None
        }
    }
}

/// Store a reading interpretation in Redis with TTL.
async fn cache_set(
    redis_client: &Option<redis::aio::ConnectionManager>,
    cache_key: &str,
    value: &str,
) {
    if let Some(conn) = redis_client.as_ref() {
        let mut conn = conn.clone();
        let result: Result<(), _> = conn
            .set_ex(cache_key, value, CACHE_TTL_SECS)
            .await;
        if let Err(e) = result {
            tracing::warn!("Redis SET failed for {}: {}", cache_key, e);
        }
    }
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
    let (response, _saju_result, _analysis) = compute_manseryeok_from_fields(
        &params.birth_date,
        &params.birth_time,
        &params.calendar_type,
        params.is_leap_month,
    )?;
    Ok(Json(response))
}

// ---------------------------------------------------------------------------
// GET /reading/stream (SSE)
// ---------------------------------------------------------------------------

/// GET /internal/saju/reading/stream
///
/// Streams a saju reading as Server-Sent Events. Events:
/// - `saju_data`: Initial computed 만세력 data (JSON)
/// - `interpretation`: Streaming text chunks from Claude AI
/// - `warning`: Validation warnings (if response validation flags issues)
/// - `done`: Stream complete
async fn stream_reading(
    Query(params): Query<ReadingRequest>,
    State(state): State<AppState>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, (StatusCode, Json<ErrorResponse>)> {
    // Step 1: Compute manseryeok data
    let reading_type = parse_reading_type(&params.reading_type)?;
    let (manseryeok_response, saju_result, saju_analysis) = compute_manseryeok_from_fields(
        &params.birth_date,
        &params.birth_time,
        &params.calendar_type,
        params.is_leap_month,
    )?;

    // Step 2: Build prompt and get cache key
    let builder = PromptBuilder::new(PROMPT_VERSION);
    let built_prompt = builder.build(reading_type, &saju_result, &saju_analysis);
    let cache_key = built_prompt.cache_key_hash.clone();

    // Step 3: Check Redis cache
    let cached_text = cache_get(&state.redis_client, &cache_key).await;

    let claude_client = state.claude_client.clone();
    let redis_client = state.redis_client.clone();
    let pillars = saju_result.pillars;

    let stream = async_stream::stream! {
        // Yield saju_data event first
        match serde_json::to_string(&manseryeok_response) {
            Ok(json) => {
                yield Ok(Event::default().event("saju_data").data(json));
            }
            Err(e) => {
                yield Ok(Event::default().event("error").data(format!("Serialization error: {e}")));
                yield Ok(Event::default().event("done").data(""));
                return;
            }
        }

        // If cached, yield cached result and done
        if let Some(cached) = cached_text {
            yield Ok(Event::default().event("interpretation").data(cached));
            yield Ok(Event::default().event("done").data("cached"));
            return;
        }

        // Cache MISS: call Claude API with streaming
        let claude_request = ClaudeRequest {
            system: built_prompt.system.clone(),
            user_message: built_prompt.user_message.clone(),
            stream: true,
        };

        match claude_client.stream_message(&claude_request).await {
            Ok(claude_stream) => {
                let mut full_text = String::new();
                futures_util::pin_mut!(claude_stream);

                while let Some(event_result) = claude_stream.next().await {
                    match event_result {
                        Ok(ClaudeSseEvent::ContentDelta { text }) => {
                            full_text.push_str(&text);
                            yield Ok(Event::default().event("interpretation").data(text));
                        }
                        Ok(ClaudeSseEvent::MessageStop) => {
                            // Stream complete; validate and cache
                            break;
                        }
                        Ok(ClaudeSseEvent::Error { message }) => {
                            yield Ok(Event::default().event("error").data(message));
                            break;
                        }
                        Ok(_) => {
                            // Ignore MessageStart, MessageDelta, etc.
                        }
                        Err(e) => {
                            yield Ok(Event::default().event("error").data(format!("Stream error: {e}")));
                            break;
                        }
                    }
                }

                // Validate response against computed saju data (SAJU-07)
                if !full_text.is_empty() {
                    let validation = ai::validate_response(&full_text, &pillars);
                    if validation.is_valid {
                        // Cache valid response (TTL 30 days, D-07)
                        cache_set(&redis_client, &cache_key, &full_text).await;
                    } else {
                        let warnings_str = validation.warnings.join("; ");
                        yield Ok(Event::default().event("warning").data(
                            format!("validation_failed: {warnings_str}")
                        ));
                    }
                }
            }
            Err(e) => {
                yield Ok(Event::default().event("error").data(format!("Claude API error: {e}")));
            }
        }

        yield Ok(Event::default().event("done").data(""));
    };

    Ok(Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    ))
}

// ---------------------------------------------------------------------------
// POST /reading (non-streaming fallback)
// ---------------------------------------------------------------------------

/// POST /internal/saju/reading
///
/// Non-streaming saju reading. Returns the complete interpretation as JSON.
/// Uses send_message() instead of stream_message() for the Claude API call.
async fn post_reading(
    State(state): State<AppState>,
    Json(params): Json<ReadingRequest>,
) -> Result<Json<ReadingResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Step 1: Compute manseryeok data
    let reading_type = parse_reading_type(&params.reading_type)?;
    let (manseryeok_response, saju_result, saju_analysis) = compute_manseryeok_from_fields(
        &params.birth_date,
        &params.birth_time,
        &params.calendar_type,
        params.is_leap_month,
    )?;

    // Step 2: Build prompt and get cache key
    let builder = PromptBuilder::new(PROMPT_VERSION);
    let built_prompt = builder.build(reading_type, &saju_result, &saju_analysis);
    let cache_key = built_prompt.cache_key_hash.clone();

    // Step 3: Check Redis cache
    if let Some(cached_text) = cache_get(&state.redis_client, &cache_key).await {
        return Ok(Json(ReadingResponse {
            saju_data: manseryeok_response,
            interpretation: cached_text,
            reading_type: params.reading_type,
            cached: true,
        }));
    }

    // Step 4: Call Claude API (non-streaming)
    let claude_request = ClaudeRequest {
        system: built_prompt.system,
        user_message: built_prompt.user_message,
        stream: false,
    };

    let claude_response = state
        .claude_client
        .send_message(&claude_request)
        .await
        .map_err(|e| internal_error(format!("Claude API error: {e}")))?;

    let interpretation = claude_response.content;

    // Step 5: Validate response against saju data (SAJU-07)
    let validation = ai::validate_response(&interpretation, &saju_result.pillars);
    if !validation.is_valid {
        tracing::warn!(
            cache_key = %cache_key,
            warnings = ?validation.warnings,
            "AI response validation failed"
        );
        // Return interpretation anyway but don't cache invalid responses
        return Ok(Json(ReadingResponse {
            saju_data: manseryeok_response,
            interpretation,
            reading_type: params.reading_type,
            cached: false,
        }));
    }

    // Step 6: Cache valid response (TTL 30 days, D-07)
    cache_set(&state.redis_client, &cache_key, &interpretation).await;

    Ok(Json(ReadingResponse {
        saju_data: manseryeok_response,
        interpretation,
        reading_type: params.reading_type,
        cached: false,
    }))
}

// ---------------------------------------------------------------------------
// Router
// ---------------------------------------------------------------------------

/// Build the internal saju router
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/manseryeok", get(get_manseryeok))
        .route("/reading/stream", get(stream_reading))
        .route("/reading", post(post_reading))
}
