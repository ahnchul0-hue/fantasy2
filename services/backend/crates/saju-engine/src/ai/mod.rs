//! Claude AI client and response parsing
//! - HTTP client wrapper for Claude Messages API
//! - Response validation against computed saju data
//! - Retry and error handling

pub mod client;
pub mod sse_parser;
pub mod types;
pub mod validation;

pub use client::ClaudeClient;
pub use types::{ClaudeConfig, ClaudeError, ClaudeRequest, ClaudeResponse, SseEvent};
pub use validation::{validate_response, ValidationResult};
