---
phase: 05-ai-integration-basic-saju-reading
plan: "03"
subsystem: ai
tags: [prompt-engineering, anti-hallucination, saju, sha256, caching, korean-nlp]

requires:
  - phase: 05-ai-integration-basic-saju-reading
    plan: "01"
    provides: SajuAnalysis, TenGodAnalysis, FiveElementBalance, HiddenStemsAnalysis types
  - phase: 05-ai-integration-basic-saju-reading
    plan: "02"
    provides: ClaudeRequest type, Claude API client
provides:
  - PromptBuilder for composing system + data + instruction prompts
  - ReadingType enum (Basic, Personality, Aptitude)
  - BuiltPrompt struct with cache_key_hash for Redis
  - Anti-hallucination system prompt with Korean saju expert role
  - Structured saju data injection (markdown tables for AI)
  - Per-reading-type instruction templates
affects: [05-04-prompt-to-api, 05-05-reading-orchestrator, 08-content-expansion]

tech-stack:
  added: [sha2 0.10]
  patterns: [modular-prompt-composition, anti-hallucination-anchoring, deterministic-cache-keys]

key-files:
  created:
    - services/backend/crates/saju-engine/src/prompts/types.rs
    - services/backend/crates/saju-engine/src/prompts/system_prompt.rs
    - services/backend/crates/saju-engine/src/prompts/data_module.rs
    - services/backend/crates/saju-engine/src/prompts/instruction_module.rs
    - services/backend/crates/saju-engine/src/prompts/builder.rs
  modified:
    - services/backend/crates/saju-engine/src/prompts/mod.rs
    - services/backend/crates/saju-engine/Cargo.toml
    - services/backend/Cargo.toml

key-decisions:
  - "SHA-256 cache key from pillars + reading_type + version for Redis caching (D-07)"
  - "Same system prompt for Basic/Personality/Aptitude; future reading types will diverge"
  - "Traditional right-to-left column order (시주/일주/월주/년주) in data tables"

patterns-established:
  - "Modular prompt composition: system_prompt + data_module + instruction_module -> builder"
  - "Anti-hallucination anchoring: data section begins with engine-computed disclaimer"
  - "Korean triplet formatting: 한자(한글/오행) for stems and branches"

requirements-completed: [SAJU-01, SAJU-06, SAJU-07]

duration: 9min
completed: 2026-03-27
---

# Plan 05-03: Prompt Template System Summary

**Modular prompt builder with anti-hallucination directives, structured saju data injection, and SHA-256 cache keys for Basic/Personality/Aptitude readings**

## Performance

- **Duration:** 9 min
- **Started:** 2026-03-27T03:54:41Z
- **Completed:** 2026-03-27T04:03:41Z
- **Tasks:** 5
- **Files modified:** 8

## Accomplishments
- Modular prompt system: system + data + instruction modules compose via PromptBuilder
- Anti-hallucination directives embedded in system prompt and data section headers
- Structured Korean markdown tables with traditional 시주/일주/월주/년주 column order
- Reading-type-specific instructions: Basic (4-category, 7-10 paragraphs), Personality, Aptitude
- Deterministic SHA-256 cache keys for Redis caching (D-07)
- 38 tests across all prompt submodules (exceeds 17+ requirement)

## Task Commits

Each task was committed atomically:

1. **Task 1: Define prompt types and reading type enum** - `b9d92c7` (feat)
2. **Task 2: Implement system prompt with anti-hallucination directives** - `62725b1` (feat)
3. **Task 3: Implement saju data injection module** - `c04ea88` (feat)
4. **Task 4: Implement instruction module for each reading type** - `44a6250` (feat)
5. **Task 5: Implement prompt builder composing all modules** - `533cdce` (feat)

## Files Created/Modified
- `services/backend/crates/saju-engine/src/prompts/types.rs` - ReadingType, PromptModule, PromptTemplate, BuiltPrompt types
- `services/backend/crates/saju-engine/src/prompts/system_prompt.rs` - 40-year saju expert system prompt with anti-hallucination
- `services/backend/crates/saju-engine/src/prompts/data_module.rs` - Saju data formatting as structured Korean tables
- `services/backend/crates/saju-engine/src/prompts/instruction_module.rs` - Per-reading-type interpretation instructions
- `services/backend/crates/saju-engine/src/prompts/builder.rs` - PromptBuilder composing all modules with SHA-256 caching
- `services/backend/crates/saju-engine/src/prompts/mod.rs` - Module declarations and re-exports
- `services/backend/crates/saju-engine/Cargo.toml` - Added sha2 dependency
- `services/backend/Cargo.toml` - Added sha2 to workspace dependencies

## Decisions Made
- SHA-256 cache key from pillars + reading_type + version enables Redis caching per D-07
- All Phase 5 reading types (Basic/Personality/Aptitude) share the same system prompt; future reading types (Compatibility, DailyFortune) in Phase 8 will get different system prompts
- Traditional right-to-left column order (시주/일주/월주/년주) matches how saju charts are conventionally read
- Korean triplet format "한자(한글/오행)" for stems and branches provides maximum clarity for the AI

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Added chrono Datelike/Timelike imports for date formatting**
- **Found during:** Task 3 (data_module implementation)
- **Issue:** chrono 0.4.44 requires `Datelike` trait import for `.year()`, `.month()`, `.day()` methods and `Timelike` for `.hour()`, `.minute()`
- **Fix:** Added `use chrono::{Datelike, Timelike}` to data_module.rs
- **Files modified:** data_module.rs
- **Verification:** Build and all 12 data_module tests pass
- **Committed in:** c04ea88

---

**Total deviations:** 1 auto-fixed (1 blocking)
**Impact on plan:** Minor import fix, no scope creep.

## Issues Encountered
None beyond the chrono trait import fix documented above.

## User Setup Required
None - no external service configuration required.

## Known Stubs
None - all modules produce complete output from computed saju data.

## Next Phase Readiness
- PromptBuilder is ready for integration with the Claude API client (Plan 05-04)
- ReadingType and BuiltPrompt are re-exported at `saju_engine::prompts::{PromptBuilder, ReadingType, BuiltPrompt}`
- The builder's output maps directly to ClaudeRequest (system -> system, user_message -> user_message)

## Self-Check: PASSED

All 6 created files verified present. All 5 task commits verified in git log.

---
*Phase: 05-ai-integration-basic-saju-reading*
*Completed: 2026-03-27*
