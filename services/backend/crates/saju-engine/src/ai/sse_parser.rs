//! SSE (Server-Sent Events) parser for Claude API streaming responses.
//!
//! The Claude Messages API streaming format sends events as:
//! ```text
//! event: message_start
//! data: {"type":"message_start","message":{"model":"claude-sonnet-4-20250514",...}}
//!
//! event: content_block_delta
//! data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"hello"}}
//!
//! event: message_delta
//! data: {"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":123}}
//!
//! event: message_stop
//! data: {"type":"message_stop"}
//! ```
//!
//! This module provides a stateful line-by-line parser that accumulates
//! `event:` and `data:` lines and emits [`SseEvent`] values on blank lines.

use serde_json::Value;

use super::types::SseEvent;

// ---------------------------------------------------------------------------
// SseLineParser
// ---------------------------------------------------------------------------

/// Stateful parser that accumulates SSE event and data lines,
/// emitting a parsed [`SseEvent`] when a blank line (event boundary) is encountered.
#[derive(Debug)]
pub struct SseLineParser {
    /// The current event type (e.g., "message_start", "content_block_delta").
    current_event: Option<String>,
    /// The current data payload (raw JSON string).
    current_data: Option<String>,
}

impl SseLineParser {
    /// Create a new parser with empty state.
    pub fn new() -> Self {
        Self {
            current_event: None,
            current_data: None,
        }
    }

    /// Feed a single line from the SSE stream.
    ///
    /// Returns `Some(event)` when a complete event+data pair is parsed
    /// (triggered by a blank line). Returns `None` if still accumulating
    /// or if the line is a comment/unrecognized.
    pub fn feed_line(&mut self, line: &str) -> Option<SseEvent> {
        let line = line.trim_end_matches('\r');

        // Comment lines (starting with ':') are ignored per SSE spec
        if line.starts_with(':') {
            return None;
        }

        // Blank line = event boundary
        if line.is_empty() {
            return self.emit_event();
        }

        // Parse "event: <type>" lines
        if let Some(event_type) = line.strip_prefix("event: ") {
            self.current_event = Some(event_type.to_string());
            return None;
        }

        // Parse "data: <json>" lines
        if let Some(data) = line.strip_prefix("data: ") {
            self.current_data = Some(data.to_string());
            return None;
        }

        // Unrecognized line format -- ignore
        None
    }

    /// Try to emit an event from the accumulated state, then reset.
    fn emit_event(&mut self) -> Option<SseEvent> {
        let event_type = self.current_event.take()?;
        let data = self.current_data.take();

        parse_sse_event(&event_type, data.as_deref())
    }
}

impl Default for SseLineParser {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Event parsing
// ---------------------------------------------------------------------------

/// Parse a complete SSE event from its type and data payload.
fn parse_sse_event(event_type: &str, data: Option<&str>) -> Option<SseEvent> {
    match event_type {
        "message_start" => parse_message_start(data?),
        "content_block_delta" => parse_content_delta(data?),
        "message_delta" => parse_message_delta(data?),
        "message_stop" => Some(SseEvent::MessageStop),
        "error" => parse_error(data),
        // Ignore ping, content_block_start, content_block_stop, etc.
        _ => None,
    }
}

/// Parse a `message_start` event, extracting the model name.
fn parse_message_start(data: &str) -> Option<SseEvent> {
    let json: Value = serde_json::from_str(data).ok()?;
    let model = json
        .get("message")?
        .get("model")?
        .as_str()?
        .to_string();
    Some(SseEvent::MessageStart { model })
}

/// Parse a `content_block_delta` event, extracting the text delta.
fn parse_content_delta(data: &str) -> Option<SseEvent> {
    let json: Value = serde_json::from_str(data).ok()?;
    let text = json.get("delta")?.get("text")?.as_str()?.to_string();
    Some(SseEvent::ContentDelta { text })
}

/// Parse a `message_delta` event, extracting stop reason and output tokens.
fn parse_message_delta(data: &str) -> Option<SseEvent> {
    let json: Value = serde_json::from_str(data).ok()?;
    let stop_reason = json
        .get("delta")?
        .get("stop_reason")?
        .as_str()?
        .to_string();
    let output_tokens = json.get("usage")?.get("output_tokens")?.as_u64()? as u32;
    Some(SseEvent::MessageDelta {
        stop_reason,
        output_tokens,
    })
}

/// Parse an `error` event.
fn parse_error(data: Option<&str>) -> Option<SseEvent> {
    let data = data?;
    let json: Value = serde_json::from_str(data).ok()?;
    let message = json
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|m| m.as_str())
        .unwrap_or("Unknown error")
        .to_string();
    Some(SseEvent::Error { message })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_content_delta_korean_text() {
        let mut parser = SseLineParser::new();
        assert!(parser.feed_line("event: content_block_delta").is_none());
        assert!(parser
            .feed_line(
                r#"data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"당신의 사주를"}}"#
            )
            .is_none());

        let event = parser.feed_line("").expect("should emit event");
        assert_eq!(
            event,
            SseEvent::ContentDelta {
                text: "당신의 사주를".to_string()
            }
        );
    }

    #[test]
    fn test_parse_message_start() {
        let mut parser = SseLineParser::new();
        parser.feed_line("event: message_start");
        parser.feed_line(
            r#"data: {"type":"message_start","message":{"id":"msg_123","model":"claude-sonnet-4-20250514","role":"assistant","content":[],"usage":{"input_tokens":50,"output_tokens":0}}}"#,
        );

        let event = parser.feed_line("").expect("should emit event");
        assert_eq!(
            event,
            SseEvent::MessageStart {
                model: "claude-sonnet-4-20250514".to_string()
            }
        );
    }

    #[test]
    fn test_parse_message_delta() {
        let mut parser = SseLineParser::new();
        parser.feed_line("event: message_delta");
        parser.feed_line(
            r#"data: {"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":456}}"#,
        );

        let event = parser.feed_line("").expect("should emit event");
        assert_eq!(
            event,
            SseEvent::MessageDelta {
                stop_reason: "end_turn".to_string(),
                output_tokens: 456,
            }
        );
    }

    #[test]
    fn test_parse_message_stop() {
        let mut parser = SseLineParser::new();
        parser.feed_line("event: message_stop");
        parser.feed_line(r#"data: {"type":"message_stop"}"#);

        let event = parser.feed_line("").expect("should emit event");
        assert_eq!(event, SseEvent::MessageStop);
    }

    #[test]
    fn test_multi_line_stream_sequence() {
        let mut parser = SseLineParser::new();
        let lines = [
            "event: message_start",
            r#"data: {"type":"message_start","message":{"id":"msg_1","model":"claude-sonnet-4-20250514","role":"assistant","content":[],"usage":{"input_tokens":10,"output_tokens":0}}}"#,
            "",
            "event: content_block_delta",
            r#"data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"Hello"}}"#,
            "",
            "event: content_block_delta",
            r#"data: {"type":"content_block_delta","delta":{"type":"text_delta","text":" world"}}"#,
            "",
            "event: message_delta",
            r#"data: {"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":null},"usage":{"output_tokens":5}}"#,
            "",
            "event: message_stop",
            r#"data: {"type":"message_stop"}"#,
            "",
        ];

        let mut events = Vec::new();
        for line in &lines {
            if let Some(event) = parser.feed_line(line) {
                events.push(event);
            }
        }

        assert_eq!(events.len(), 5);
        assert!(matches!(&events[0], SseEvent::MessageStart { model } if model == "claude-sonnet-4-20250514"));
        assert_eq!(
            events[1],
            SseEvent::ContentDelta {
                text: "Hello".to_string()
            }
        );
        assert_eq!(
            events[2],
            SseEvent::ContentDelta {
                text: " world".to_string()
            }
        );
        assert!(matches!(&events[3], SseEvent::MessageDelta { stop_reason, output_tokens } if stop_reason == "end_turn" && *output_tokens == 5));
        assert_eq!(events[4], SseEvent::MessageStop);
    }

    #[test]
    fn test_ignore_comment_lines() {
        let mut parser = SseLineParser::new();
        assert!(parser.feed_line(": this is a comment").is_none());
        assert!(parser.feed_line(":ping").is_none());

        // Comments should not interfere with normal parsing
        parser.feed_line("event: content_block_delta");
        parser.feed_line(": another comment");
        parser.feed_line(
            r#"data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"test"}}"#,
        );
        let event = parser.feed_line("").expect("should emit event");
        assert_eq!(
            event,
            SseEvent::ContentDelta {
                text: "test".to_string()
            }
        );
    }

    #[test]
    fn test_malformed_data_returns_none() {
        let mut parser = SseLineParser::new();
        parser.feed_line("event: content_block_delta");
        parser.feed_line("data: not valid json at all");
        // Should return None (graceful handling), not panic
        assert!(parser.feed_line("").is_none());
    }

    #[test]
    fn test_missing_data_returns_none() {
        let mut parser = SseLineParser::new();
        // Event type without data
        parser.feed_line("event: content_block_delta");
        // Blank line but no data was provided
        assert!(parser.feed_line("").is_none());
    }

    #[test]
    fn test_parse_error_event() {
        let mut parser = SseLineParser::new();
        parser.feed_line("event: error");
        parser.feed_line(
            r#"data: {"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
        );
        let event = parser.feed_line("").expect("should emit event");
        assert_eq!(
            event,
            SseEvent::Error {
                message: "Overloaded".to_string()
            }
        );
    }

    #[test]
    fn test_carriage_return_handling() {
        let mut parser = SseLineParser::new();
        parser.feed_line("event: content_block_delta\r");
        parser.feed_line(
            "data: {\"type\":\"content_block_delta\",\"delta\":{\"type\":\"text_delta\",\"text\":\"ok\"}}\r",
        );
        let event = parser.feed_line("").expect("should emit event");
        assert_eq!(
            event,
            SseEvent::ContentDelta {
                text: "ok".to_string()
            }
        );
    }

    #[test]
    fn test_unknown_event_type_ignored() {
        let mut parser = SseLineParser::new();
        parser.feed_line("event: content_block_start");
        parser.feed_line(r#"data: {"type":"content_block_start","content_block":{"type":"text","text":""}}"#);
        // Unknown event types should be silently ignored
        assert!(parser.feed_line("").is_none());
    }
}
