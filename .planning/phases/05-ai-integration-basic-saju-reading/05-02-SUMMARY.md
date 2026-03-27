---
phase: 05-ai-integration-basic-saju-reading
plan: "02"
subsystem: ai
tags: [claude-api, reqwest, sse, streaming, circuit-breaker, validation, anti-hallucination]

# Dependency graph
requires:
  - phase: 03-manseryeok-core-engine
    provides: FourPillars, HeavenlyStem, EarthlyBranch, FiveElement types
provides:
  - ClaudeClient with send_message (non-streaming) and stream_message (SSE)
  - SseLineParser for Claude SSE event parsing
  - validate_response for anti-hallucination checks (SAJU-07)
  - ClaudeConfig, ClaudeRequest, ClaudeResponse, SseEvent, ClaudeError types
affects: [05-03-prompt-templates, 05-04-basic-saju-reading, 05-05-saju-analysis, 10-ab-testing]

# Tech tracking
tech-stack:
  added: [reqwest 0.12 (HTTP client), futures-util 0.3 (stream), async-stream 0.3 (SSE)]
  patterns: [circuit-breaker, exponential-backoff-retry, sse-line-parser, anti-hallucination-validation]

key-files:
  created:
    - services/backend/crates/saju-engine/src/ai/types.rs
    - services/backend/crates/saju-engine/src/ai/sse_parser.rs
    - services/backend/crates/saju-engine/src/ai/client.rs
    - services/backend/crates/saju-engine/src/ai/validation.rs
  modified:
    - services/backend/Cargo.toml
    - services/backend/crates/saju-engine/Cargo.toml
    - services/backend/crates/saju-engine/src/ai/mod.rs

key-decisions:
  - "Circuit breaker: 5 consecutive failures -> 30s open, resets on success"
  - "Exponential backoff: 1s, 2s, 4s for 429/500/502/503 retries"
  - "Validation PASS requires day stem + 2 other pillar stems; day stem only = WARN but valid"
  - "Anti-hallucination: contradictory day master claims cause validation failure"

patterns-established:
  - "Circuit breaker pattern for external API resilience"
  - "SSE line-by-line stateful parser for streaming responses"
  - "Response validation against computed saju data for AI accuracy"

requirements-completed: [SAJU-07]

# Metrics
duration: 9min
completed: 2026-03-27
---

# Phase 05 Plan 02: Claude API Client Summary

**Rust HTTP client for Claude Messages API with SSE streaming, circuit breaker, retry, and anti-hallucination validation against computed saju pillars**

## Performance

- **Duration:** 9 min
- **Started:** 2026-03-27T03:40:04Z
- **Completed:** 2026-03-27T03:49:52Z
- **Tasks:** 5
- **Files modified:** 7

## Accomplishments
- Complete Claude Messages API client with non-streaming and SSE streaming modes
- SSE parser handling all Claude event types (message_start, content_block_delta, message_delta, message_stop, error)
- Resilience: circuit breaker (5 failures -> 30s open) + exponential backoff retry (1s/2s/4s)
- Anti-hallucination validation checking AI responses reference actual saju data (SAJU-07)
- 29 unit tests across 4 modules (types: 3, sse_parser: 11, client: 7, validation: 8)

## Task Commits

Each task was committed atomically:

1. **Task 1: Add dependencies and create AI client types** - `b41560d` (feat)
2. **Task 2: Implement SSE event parser** - `f59e14d` (feat)
3. **Task 3: Implement Claude HTTP client** - `8ed4013` (feat)
4. **Task 4: Implement AI response validation** - `c17a9b1` (feat)
5. **Task 5: Wire AI module exports** - `667d145` (chore)

## Files Created/Modified
- `services/backend/Cargo.toml` - Added reqwest, futures-util, async-stream workspace deps
- `services/backend/crates/saju-engine/Cargo.toml` - Added reqwest, futures-util, async-stream, tokio deps
- `services/backend/crates/saju-engine/src/ai/mod.rs` - Module declarations and re-exports
- `services/backend/crates/saju-engine/src/ai/types.rs` - ClaudeConfig, ClaudeRequest, ClaudeResponse, SseEvent, ClaudeError, API body types
- `services/backend/crates/saju-engine/src/ai/sse_parser.rs` - SseLineParser with stateful event/data accumulation
- `services/backend/crates/saju-engine/src/ai/client.rs` - ClaudeClient with send_message, stream_message, circuit breaker, retry
- `services/backend/crates/saju-engine/src/ai/validation.rs` - validate_response checking stems/elements against FourPillars

## Decisions Made
- Circuit breaker threshold set to 5 consecutive failures with 30s open duration (matches plan spec)
- Anthropic API version header: "2023-06-01" (stable version)
- Default model: "claude-sonnet-4-20250514" (configurable via ClaudeConfig)
- Validation: day stem referenced + 2 other pillar stems = PASS; day stem only = valid with warning
- Contradictory day master detection: if AI claims wrong stem is 일간, validation fails
- SSE parser ignores unknown event types (content_block_start, ping) gracefully

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered
None.

## User Setup Required
None - no external service configuration required.

## Known Stubs
None - all functionality is wired. The ClaudeClient requires a valid API key at runtime but this is expected configuration, not a stub.

## Next Phase Readiness
- Claude API client ready for prompt templates (Plan 05-03) and basic saju reading (Plan 05-04)
- validate_response can be called after any AI interpretation to check for hallucination
- SseEvent stream can be piped through to downstream consumers (future SSE to Flutter)

## Self-Check: PASSED

- All 6 created/modified files verified on disk
- All 5 task commits verified in git history (b41560d, f59e14d, 8ed4013, c17a9b1, 667d145)
- 29 AI module unit tests pass, 0 failures, 0 warnings

---
*Phase: 05-ai-integration-basic-saju-reading*
*Completed: 2026-03-27*
