//! Types for the Claude API client.
//!
//! Defines configuration, request/response structs, SSE event types,
//! and error types for communicating with the Claude Messages API.

use serde::{Deserialize, Serialize};
use std::fmt;

// ---------------------------------------------------------------------------
// ClaudeConfig
// ---------------------------------------------------------------------------

/// Configuration for the Claude API client.
#[derive(Debug, Clone)]
pub struct ClaudeConfig {
    /// Anthropic API key (x-api-key header).
    pub api_key: String,
    /// Model identifier (e.g., "claude-sonnet-4-20250514").
    pub model: String,
    /// Maximum tokens for the response.
    pub max_tokens: u32,
    /// HTTP request timeout in seconds.
    pub timeout_secs: u64,
    /// Maximum retry attempts for transient errors.
    pub max_retries: u32,
    /// Base URL for the Claude API.
    pub base_url: String,
}

impl Default for ClaudeConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            model: "claude-sonnet-4-20250514".to_string(),
            max_tokens: 4096,
            timeout_secs: 30,
            max_retries: 3,
            base_url: "https://api.anthropic.com".to_string(),
        }
    }
}

// ---------------------------------------------------------------------------
// ClaudeRequest
// ---------------------------------------------------------------------------

/// A request to send to the Claude Messages API.
#[derive(Debug, Clone, Serialize)]
pub struct ClaudeRequest {
    /// System prompt providing context and instructions.
    pub system: String,
    /// User message content.
    pub user_message: String,
    /// Whether to use streaming (SSE) mode.
    pub stream: bool,
}

// ---------------------------------------------------------------------------
// ClaudeResponse
// ---------------------------------------------------------------------------

/// Parsed response from a non-streaming Claude API call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaudeResponse {
    /// The text content of the response.
    pub content: String,
    /// Model that generated the response.
    pub model: String,
    /// Number of input tokens consumed.
    pub input_tokens: u32,
    /// Number of output tokens generated.
    pub output_tokens: u32,
    /// Reason the generation stopped (e.g., "end_turn", "max_tokens").
    pub stop_reason: String,
}

// ---------------------------------------------------------------------------
// SseEvent
// ---------------------------------------------------------------------------

/// Events emitted during a streaming (SSE) Claude API response.
#[derive(Debug, Clone, PartialEq)]
pub enum SseEvent {
    /// The message has started; includes the model name.
    MessageStart { model: String },
    /// A content delta containing generated text.
    ContentDelta { text: String },
    /// Message-level delta with stop information and token usage.
    MessageDelta {
        stop_reason: String,
        output_tokens: u32,
    },
    /// The message stream has completed.
    MessageStop,
    /// An error occurred during streaming.
    Error { message: String },
}

impl fmt::Display for SseEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SseEvent::MessageStart { model } => write!(f, "message_start(model={model})"),
            SseEvent::ContentDelta { text } => write!(f, "content_delta({text})"),
            SseEvent::MessageDelta {
                stop_reason,
                output_tokens,
            } => write!(f, "message_delta(stop={stop_reason}, tokens={output_tokens})"),
            SseEvent::MessageStop => write!(f, "message_stop"),
            SseEvent::Error { message } => write!(f, "error({message})"),
        }
    }
}

// ---------------------------------------------------------------------------
// ClaudeError
// ---------------------------------------------------------------------------

/// Errors that can occur when communicating with the Claude API.
#[derive(Debug, thiserror::Error)]
pub enum ClaudeError {
    /// Network-level error (DNS, connection refused, etc.).
    #[error("Network error: {0}")]
    NetworkError(String),

    /// Rate limited by the API (HTTP 429).
    #[error("Rate limited (retry after {retry_after_secs:?}s)")]
    RateLimited { retry_after_secs: Option<u64> },

    /// Server error (HTTP 5xx).
    #[error("Server error {status}: {body}")]
    ServerError { status: u16, body: String },

    /// Request timed out.
    #[error("Request timed out")]
    Timeout,

    /// Failed to parse the API response.
    #[error("Parse error: {0}")]
    ParseError(String),

    /// AI response failed validation against computed saju data.
    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    /// Circuit breaker is open; requests are being rejected.
    #[error("Circuit breaker is open")]
    CircuitOpen,
}

// ---------------------------------------------------------------------------
// API body types (internal serialization)
// ---------------------------------------------------------------------------

/// Message in the Claude Messages API format.
#[derive(Debug, Serialize)]
pub(crate) struct ApiMessage {
    pub role: String,
    pub content: String,
}

/// Request body for the Claude Messages API.
#[derive(Debug, Serialize)]
pub(crate) struct ApiRequestBody {
    pub model: String,
    pub max_tokens: u32,
    pub system: String,
    pub messages: Vec<ApiMessage>,
    pub stream: bool,
}

/// Top-level API response (non-streaming).
#[derive(Debug, Deserialize)]
pub(crate) struct ApiResponseBody {
    pub content: Vec<ApiContentBlock>,
    pub model: String,
    pub stop_reason: Option<String>,
    pub usage: ApiUsage,
}

/// Content block in an API response.
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub(crate) struct ApiContentBlock {
    #[serde(rename = "type")]
    pub block_type: String,
    pub text: Option<String>,
}

/// Token usage from the API.
#[derive(Debug, Deserialize)]
pub(crate) struct ApiUsage {
    pub input_tokens: u32,
    pub output_tokens: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_claude_config_default() {
        let config = ClaudeConfig::default();
        assert_eq!(config.model, "claude-sonnet-4-20250514");
        assert_eq!(config.max_tokens, 4096);
        assert_eq!(config.timeout_secs, 30);
        assert_eq!(config.max_retries, 3);
        assert_eq!(config.base_url, "https://api.anthropic.com");
    }

    #[test]
    fn test_sse_event_display() {
        let event = SseEvent::ContentDelta {
            text: "hello".to_string(),
        };
        assert_eq!(format!("{event}"), "content_delta(hello)");
    }

    #[test]
    fn test_claude_error_display() {
        let err = ClaudeError::RateLimited {
            retry_after_secs: Some(30),
        };
        assert!(format!("{err}").contains("Rate limited"));

        let err = ClaudeError::CircuitOpen;
        assert!(format!("{err}").contains("Circuit breaker"));
    }
}
