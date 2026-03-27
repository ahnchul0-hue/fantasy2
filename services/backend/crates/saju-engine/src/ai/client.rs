//! Claude Messages API HTTP client with streaming, retry, and circuit breaker.
//!
//! Provides [`ClaudeClient`] which wraps `reqwest` to communicate with the
//! Claude Messages API. Supports both non-streaming (`send_message`) and
//! streaming (`stream_message`) modes.
//!
//! # Features
//! - Exponential backoff retry for 429/500/502/503
//! - Circuit breaker (5 consecutive failures -> 30s open)
//! - SSE streaming with line-by-line parsing
//! - Proper headers (`x-api-key`, `anthropic-version`)

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use reqwest::StatusCode;

use super::sse_parser::SseLineParser;
use super::types::{
    ApiContentBlock, ApiMessage, ApiRequestBody, ApiResponseBody, ApiUsage, ClaudeConfig,
    ClaudeError, ClaudeRequest, ClaudeResponse, SseEvent,
};

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Number of consecutive failures before the circuit breaker opens.
const CIRCUIT_BREAKER_THRESHOLD: u32 = 5;

/// Duration the circuit breaker stays open before allowing a probe request.
const CIRCUIT_BREAKER_DURATION: Duration = Duration::from_secs(30);

/// Anthropic API version header value.
const ANTHROPIC_VERSION: &str = "2023-06-01";

// ---------------------------------------------------------------------------
// ClaudeClient
// ---------------------------------------------------------------------------

/// HTTP client for the Claude Messages API with retry and circuit breaker.
pub struct ClaudeClient {
    http_client: reqwest::Client,
    config: ClaudeConfig,
    /// Circuit breaker: count of consecutive failures.
    consecutive_failures: AtomicU32,
    /// Circuit breaker: time until which the circuit is open.
    circuit_open_until: Mutex<Option<Instant>>,
}

impl ClaudeClient {
    /// Create a new client with the given configuration.
    pub fn new(config: ClaudeConfig) -> Self {
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(config.timeout_secs))
            .build()
            .expect("Failed to build reqwest client");

        Self {
            http_client,
            config,
            consecutive_failures: AtomicU32::new(0),
            circuit_open_until: Mutex::new(None),
        }
    }

    /// Send a non-streaming message to the Claude API.
    ///
    /// Retries on 429 (rate limited) and 500/502/503 (server errors)
    /// with exponential backoff. Respects the circuit breaker.
    pub async fn send_message(
        &self,
        request: &ClaudeRequest,
    ) -> Result<ClaudeResponse, ClaudeError> {
        self.check_circuit_breaker()?;

        let mut last_error = ClaudeError::Timeout;

        for attempt in 0..=self.config.max_retries {
            if attempt > 0 {
                let delay = Self::retry_delay(attempt);
                tokio::time::sleep(delay).await;
            }

            match self.execute_request(request, false).await {
                Ok(response) => {
                    self.record_success();
                    return Ok(response);
                }
                Err(err) => {
                    if !Self::should_retry(&err, attempt, self.config.max_retries) {
                        self.record_failure();
                        return Err(err);
                    }
                    // For rate limiting, if we have retry_after, use that instead
                    if let ClaudeError::RateLimited {
                        retry_after_secs: Some(secs),
                    } = &err
                    {
                        tokio::time::sleep(Duration::from_secs(*secs)).await;
                    }
                    last_error = err;
                }
            }
        }

        self.record_failure();
        Err(last_error)
    }

    /// Send a streaming message to the Claude API.
    ///
    /// Returns a stream of [`SseEvent`] values. The caller should consume
    /// the stream and accumulate text from `ContentDelta` events.
    pub async fn stream_message(
        &self,
        request: &ClaudeRequest,
    ) -> Result<
        impl futures_util::Stream<Item = Result<SseEvent, ClaudeError>>,
        ClaudeError,
    > {
        self.check_circuit_breaker()?;

        let body = self.build_request_body(request, true);

        let response = self
            .http_client
            .post(format!("{}/v1/messages", self.config.base_url))
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    ClaudeError::Timeout
                } else {
                    ClaudeError::NetworkError(e.to_string())
                }
            })?;

        let status = response.status();
        if !status.is_success() {
            let status_code = status.as_u16();
            let body_text = response.text().await.unwrap_or_default();
            return Err(Self::classify_http_error(status_code, body_text, None));
        }

        self.record_success();

        let byte_stream = response.bytes_stream();

        let event_stream = async_stream::stream! {
            let mut parser = SseLineParser::new();
            let mut buffer = String::new();

            futures_util::pin_mut!(byte_stream);

            while let Some(chunk_result) = byte_stream.next().await {
                let chunk = match chunk_result {
                    Ok(c) => c,
                    Err(e) => {
                        yield Err(ClaudeError::NetworkError(e.to_string()));
                        break;
                    }
                };

                // Append chunk to buffer (handle UTF-8 boundary splits)
                let text = match std::str::from_utf8(&chunk) {
                    Ok(t) => {
                        buffer.push_str(t);
                        std::mem::take(&mut buffer)
                    }
                    Err(_) => {
                        // Incomplete UTF-8 at boundary -- buffer and continue
                        buffer.push_str(&String::from_utf8_lossy(&chunk));
                        continue;
                    }
                };

                // Process complete lines
                for line in text.split('\n') {
                    if let Some(event) = parser.feed_line(line) {
                        yield Ok(event);
                    }
                }
            }
        };

        Ok(event_stream)
    }

    // -----------------------------------------------------------------------
    // Internal helpers
    // -----------------------------------------------------------------------

    /// Build the API request body JSON.
    fn build_request_body(&self, request: &ClaudeRequest, stream: bool) -> ApiRequestBody {
        ApiRequestBody {
            model: self.config.model.clone(),
            max_tokens: self.config.max_tokens,
            system: request.system.clone(),
            messages: vec![ApiMessage {
                role: "user".to_string(),
                content: request.user_message.clone(),
            }],
            stream,
        }
    }

    /// Execute a single non-streaming HTTP request.
    async fn execute_request(
        &self,
        request: &ClaudeRequest,
        _stream: bool,
    ) -> Result<ClaudeResponse, ClaudeError> {
        let body = self.build_request_body(request, false);

        let response = self
            .http_client
            .post(format!("{}/v1/messages", self.config.base_url))
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", ANTHROPIC_VERSION)
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| {
                if e.is_timeout() {
                    ClaudeError::Timeout
                } else {
                    ClaudeError::NetworkError(e.to_string())
                }
            })?;

        let status = response.status();
        let retry_after = response
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());

        if !status.is_success() {
            let status_code = status.as_u16();
            let body_text = response.text().await.unwrap_or_default();
            return Err(Self::classify_http_error(status_code, body_text, retry_after));
        }

        let api_response: ApiResponseBody =
            response.json().await.map_err(|e| {
                ClaudeError::ParseError(format!("Failed to parse response JSON: {e}"))
            })?;

        let content = api_response
            .content
            .iter()
            .filter_map(|block| block.text.as_deref())
            .collect::<Vec<_>>()
            .join("");

        Ok(ClaudeResponse {
            content,
            model: api_response.model,
            input_tokens: api_response.usage.input_tokens,
            output_tokens: api_response.usage.output_tokens,
            stop_reason: api_response.stop_reason.unwrap_or_default(),
        })
    }

    /// Classify an HTTP error status into the appropriate ClaudeError variant.
    fn classify_http_error(
        status: u16,
        body: String,
        retry_after: Option<u64>,
    ) -> ClaudeError {
        match status {
            429 => ClaudeError::RateLimited {
                retry_after_secs: retry_after,
            },
            500 | 502 | 503 => ClaudeError::ServerError { status, body },
            _ => ClaudeError::ServerError { status, body },
        }
    }

    /// Check whether the circuit breaker allows requests.
    fn check_circuit_breaker(&self) -> Result<(), ClaudeError> {
        let guard = self
            .circuit_open_until
            .lock()
            .expect("circuit breaker mutex poisoned");

        if let Some(open_until) = *guard {
            if Instant::now() < open_until {
                return Err(ClaudeError::CircuitOpen);
            }
            // Circuit half-open: allow a probe request
            drop(guard);
            self.consecutive_failures.store(0, Ordering::SeqCst);
        }
        Ok(())
    }

    /// Record a successful request (resets circuit breaker).
    fn record_success(&self) {
        self.consecutive_failures.store(0, Ordering::SeqCst);
        let mut guard = self
            .circuit_open_until
            .lock()
            .expect("circuit breaker mutex poisoned");
        *guard = None;
    }

    /// Record a failed request (may trip circuit breaker).
    fn record_failure(&self) {
        let failures = self.consecutive_failures.fetch_add(1, Ordering::SeqCst) + 1;
        if failures >= CIRCUIT_BREAKER_THRESHOLD {
            let mut guard = self
                .circuit_open_until
                .lock()
                .expect("circuit breaker mutex poisoned");
            *guard = Some(Instant::now() + CIRCUIT_BREAKER_DURATION);
        }
    }

    /// Determine whether an error is retryable.
    fn should_retry(error: &ClaudeError, attempt: u32, max_retries: u32) -> bool {
        if attempt >= max_retries {
            return false;
        }
        matches!(
            error,
            ClaudeError::RateLimited { .. }
                | ClaudeError::ServerError { status: 500, .. }
                | ClaudeError::ServerError { status: 502, .. }
                | ClaudeError::ServerError { status: 503, .. }
                | ClaudeError::Timeout
        )
    }

    /// Calculate exponential backoff delay: 1s, 2s, 4s, ...
    fn retry_delay(attempt: u32) -> Duration {
        Duration::from_secs(1 << (attempt.saturating_sub(1)))
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> ClaudeConfig {
        ClaudeConfig {
            api_key: "test-key".to_string(),
            model: "claude-sonnet-4-20250514".to_string(),
            max_tokens: 1024,
            timeout_secs: 10,
            max_retries: 3,
            base_url: "https://api.anthropic.com".to_string(),
        }
    }

    #[test]
    fn test_circuit_breaker_opens_after_threshold() {
        let client = ClaudeClient::new(test_config());

        // Should be closed initially
        assert!(client.check_circuit_breaker().is_ok());

        // Record failures up to threshold
        for _ in 0..CIRCUIT_BREAKER_THRESHOLD {
            client.record_failure();
        }

        // Circuit should now be open
        assert!(matches!(
            client.check_circuit_breaker(),
            Err(ClaudeError::CircuitOpen)
        ));
    }

    #[test]
    fn test_circuit_breaker_resets_on_success() {
        let client = ClaudeClient::new(test_config());

        // Trip the circuit breaker
        for _ in 0..CIRCUIT_BREAKER_THRESHOLD {
            client.record_failure();
        }
        assert!(client.check_circuit_breaker().is_err());

        // Reset via success -- first clear the open_until and failures
        client.record_success();
        assert!(client.check_circuit_breaker().is_ok());
    }

    #[test]
    fn test_retry_delay_exponential() {
        assert_eq!(ClaudeClient::retry_delay(1), Duration::from_secs(1));
        assert_eq!(ClaudeClient::retry_delay(2), Duration::from_secs(2));
        assert_eq!(ClaudeClient::retry_delay(3), Duration::from_secs(4));
        assert_eq!(ClaudeClient::retry_delay(4), Duration::from_secs(8));
    }

    #[test]
    fn test_should_retry_logic() {
        // Retryable errors
        assert!(ClaudeClient::should_retry(
            &ClaudeError::RateLimited {
                retry_after_secs: Some(1)
            },
            0,
            3
        ));
        assert!(ClaudeClient::should_retry(
            &ClaudeError::ServerError {
                status: 500,
                body: String::new()
            },
            0,
            3
        ));
        assert!(ClaudeClient::should_retry(
            &ClaudeError::ServerError {
                status: 502,
                body: String::new()
            },
            0,
            3
        ));
        assert!(ClaudeClient::should_retry(
            &ClaudeError::ServerError {
                status: 503,
                body: String::new()
            },
            0,
            3
        ));
        assert!(ClaudeClient::should_retry(&ClaudeError::Timeout, 0, 3));

        // Non-retryable errors
        assert!(!ClaudeClient::should_retry(
            &ClaudeError::ServerError {
                status: 400,
                body: String::new()
            },
            0,
            3
        ));
        assert!(!ClaudeClient::should_retry(
            &ClaudeError::ServerError {
                status: 401,
                body: String::new()
            },
            0,
            3
        ));
        assert!(!ClaudeClient::should_retry(
            &ClaudeError::ParseError("bad json".to_string()),
            0,
            3
        ));
        assert!(!ClaudeClient::should_retry(
            &ClaudeError::ValidationFailed("bad".to_string()),
            0,
            3
        ));
        assert!(!ClaudeClient::should_retry(&ClaudeError::CircuitOpen, 0, 3));

        // Exceeded max retries
        assert!(!ClaudeClient::should_retry(
            &ClaudeError::ServerError {
                status: 500,
                body: String::new()
            },
            3,
            3
        ));
    }

    #[test]
    fn test_request_body_serialization() {
        let config = test_config();
        let client = ClaudeClient::new(config);

        let request = ClaudeRequest {
            system: "You are a saju expert.".to_string(),
            user_message: "Analyze this: 壬水 일간".to_string(),
            stream: false,
        };

        let body = client.build_request_body(&request, false);
        let json = serde_json::to_value(&body).expect("should serialize");

        assert_eq!(json["model"], "claude-sonnet-4-20250514");
        assert_eq!(json["max_tokens"], 1024);
        assert_eq!(json["system"], "You are a saju expert.");
        assert_eq!(json["messages"][0]["role"], "user");
        assert_eq!(json["messages"][0]["content"], "Analyze this: 壬水 일간");
        assert_eq!(json["stream"], false);
    }

    #[test]
    fn test_circuit_breaker_threshold_exact() {
        let client = ClaudeClient::new(test_config());

        // 4 failures should NOT trip the breaker (threshold is 5)
        for _ in 0..CIRCUIT_BREAKER_THRESHOLD - 1 {
            client.record_failure();
        }
        assert!(client.check_circuit_breaker().is_ok());

        // One more should trip it
        client.record_failure();
        assert!(client.check_circuit_breaker().is_err());
    }

    #[test]
    fn test_classify_http_error() {
        assert!(matches!(
            ClaudeClient::classify_http_error(429, String::new(), Some(5)),
            ClaudeError::RateLimited {
                retry_after_secs: Some(5)
            }
        ));
        assert!(matches!(
            ClaudeClient::classify_http_error(500, "internal".to_string(), None),
            ClaudeError::ServerError {
                status: 500,
                ..
            }
        ));
        assert!(matches!(
            ClaudeClient::classify_http_error(400, "bad request".to_string(), None),
            ClaudeError::ServerError {
                status: 400,
                ..
            }
        ));
    }
}
