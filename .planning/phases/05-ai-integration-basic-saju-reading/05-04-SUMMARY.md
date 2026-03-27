---
phase: 05-ai-integration-basic-saju-reading
plan: 04
subsystem: api
tags: [axum, sse, redis, claude-api, saju, streaming, caching]

requires:
  - phase: 05-01
    provides: SajuAnalysis and analyze_saju() for pillar analysis
  - phase: 05-02
    provides: ClaudeClient with stream_message/send_message and validation
  - phase: 05-03
    provides: PromptBuilder with cache key generation and reading types
provides:
  - GET /internal/saju/manseryeok endpoint for pure computation
  - GET /internal/saju/reading/stream SSE streaming endpoint
  - POST /internal/saju/reading non-streaming fallback endpoint
  - AppState extended with ClaudeClient and Redis ConnectionManager
  - Shared compute_manseryeok_from_fields() pipeline function
affects: [06-subscription, 07-quotas, 08-content-expansion]

tech-stack:
  added: [axum-extra, redis, anyhow, futures-util, async-stream, chrono (in saju-api)]
  patterns:
    - "SSE streaming with async_stream + futures_util::pin_mut! for Claude API"
    - "Redis cache with 30-day TTL on validated AI responses"
    - "Graceful Redis fallback (continue without cache if unavailable)"
    - "Shared computation pipeline reused across manseryeok/reading endpoints"

key-files:
  created:
    - services/backend/crates/saju-api/src/routes/internal_saju.rs
  modified:
    - services/backend/crates/saju-api/Cargo.toml
    - services/backend/crates/saju-api/src/main.rs
    - services/backend/crates/saju-api/src/routes/mod.rs

key-decisions:
  - "Graceful Redis init: warn + continue if Redis unavailable, no hard failure"
  - "pin_mut! used for Claude stream in async_stream! macro (impl Stream is !Unpin)"
  - "Invalid AI responses returned to client but NOT cached; warnings sent via SSE"
  - "Day pillar ten_god always None in response (always BiGyeon, self-reference convention)"

patterns-established:
  - "SSE streaming pattern: saju_data -> interpretation chunks -> validation -> done"
  - "Redis cache check before AI call, cache set after validation passes"
  - "Shared compute pipeline between GET /manseryeok and reading endpoints"

requirements-completed: [SAJU-01, SAJU-05, SAJU-07]

duration: 5min
completed: 2026-03-27
---

# Phase 05 Plan 04: Rust API Endpoints Summary

**SSE streaming + non-streaming saju reading endpoints with Redis caching and response validation**

## Performance

- **Duration:** 5 min
- **Started:** 2026-03-27T04:11:34Z
- **Completed:** 2026-03-27T04:17:03Z
- **Tasks:** 3
- **Files modified:** 4

## Accomplishments
- AppState extended with ClaudeClient (from CLAUDE_API_KEY env) and Redis connection (DB 1)
- GET /internal/saju/manseryeok returns full pillar data with ten_god, hidden_stems, element balance
- GET /internal/saju/reading/stream provides SSE streaming with saju_data/interpretation/done events
- POST /internal/saju/reading as non-streaming fallback returning complete JSON
- Redis caching (30-day TTL) only for validated AI responses
- Anti-hallucination validation after AI completion (SAJU-07)

## Task Commits

Each task was committed atomically:

1. **Task 1: Update saju-api dependencies and AppState** - `6d8e0cd` (feat)
2. **Task 2: Implement manseryeok endpoint** - `ee2729a` (feat)
3. **Task 3: Implement SSE streaming and non-streaming reading endpoints** - `d393697` (feat)

## Files Created/Modified
- `services/backend/crates/saju-api/Cargo.toml` - Added saju-engine, axum-extra, redis, futures-util, async-stream, chrono deps
- `services/backend/crates/saju-api/src/main.rs` - Extended AppState with ClaudeClient + Redis; init logic
- `services/backend/crates/saju-api/src/routes/mod.rs` - Added pub mod internal_saju
- `services/backend/crates/saju-api/src/routes/internal_saju.rs` - All 3 endpoints with full request/response types

## Decisions Made
- Graceful Redis initialization: logs warning and continues without cache if Redis unavailable (matches Phase 1 fail-open pattern)
- Used `futures_util::pin_mut!` to pin Claude SSE stream inside async_stream! macro since impl Stream is !Unpin
- Day pillar ten_god is always None in JSON response (BiGyeon is self-reference, convention to omit)
- Invalid AI responses are returned to the client with a warning event but NOT cached in Redis

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Pin stream for async_stream compatibility**
- **Found during:** Task 3 (SSE streaming endpoint)
- **Issue:** `claude_client.stream_message()` returns `impl Stream` which is `!Unpin`, causing compilation error inside `async_stream!` macro
- **Fix:** Added `futures_util::pin_mut!(claude_stream)` before the while loop
- **Files modified:** services/backend/crates/saju-api/src/routes/internal_saju.rs
- **Verification:** `cargo build -p saju-api` compiles cleanly
- **Committed in:** d393697 (Task 3 commit)

**2. [Rule 2 - Missing Critical] Graceful Redis initialization**
- **Found during:** Task 1 (AppState update)
- **Issue:** Plan showed `block_on` pattern for Redis init which would panic on failure. Backend should start without Redis
- **Fix:** Used async `match` with `Ok`/`Err` arms and tracing::warn for failed connections
- **Files modified:** services/backend/crates/saju-api/src/main.rs
- **Verification:** Build passes; log output shows graceful warning path
- **Committed in:** 6d8e0cd (Task 1 commit)

---

**Total deviations:** 2 auto-fixed (1 blocking, 1 missing critical)
**Impact on plan:** Both fixes necessary for correctness. No scope creep.

## Issues Encountered
None beyond the auto-fixed deviations.

## Known Stubs
None - all endpoints are fully wired with real data sources. AI interpretation requires a valid CLAUDE_API_KEY environment variable at runtime.

## Next Phase Readiness
- All 3 saju endpoints operational: manseryeok, streaming reading, non-streaming reading
- Ready for subscription/quota integration (Phase 6/7) to add access control
- Ready for content expansion (Phase 8) to add new reading types

---
*Phase: 05-ai-integration-basic-saju-reading*
*Completed: 2026-03-27*
