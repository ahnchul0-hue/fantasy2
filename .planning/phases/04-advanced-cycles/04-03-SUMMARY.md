---
phase: 04-advanced-cycles
plan: 03
subsystem: engine
tags: [saju, ganzhi, unified-api, calculate-cycles, fortune-cycle, rust, integration-test]

requires:
  - phase: 04-advanced-cycles
    provides: calculate_major_cycles, calculate_annual_cycle, calculate_monthly_cycle_for_date, calculate_daily_cycle from plans 01-02
  - phase: 03-core-engine
    provides: FourPillars, determine_saju_month, calculate_four_pillars, GanZhi, SajuError
provides:
  - calculate_cycles() - single entry point for all fortune cycle calculations (D-04 decision)
  - CycleResult struct with major_cycles, direction, annual_cycle, monthly_cycle, daily_cycle
  - 15 integration tests verifying full pipeline (calculate_four_pillars -> calculate_cycles)
affects: [04-04-plan, 05-ai-integration, 08-content-expansion]

tech-stack:
  added: []
  patterns: [unified API facade over individual cycle functions, date range validation at entry point]

key-files:
  created:
    - services/backend/crates/saju-engine/src/cycles/calculate_cycles.rs
    - services/backend/crates/saju-engine/tests/cycles_integration.rs
  modified:
    - services/backend/crates/saju-engine/src/cycles/mod.rs

key-decisions:
  - "calculate_cycles() validates reference_date range (1940-2100) before delegating to individual cycle functions"
  - "Saju year for 세운 determined using noon (12:00) as neutral time via determine_saju_month"
  - "Integration tests use calculate_four_pillars() for realistic end-to-end pipeline validation"

patterns-established:
  - "Unified API facade: single entry point orchestrates multiple domain calculations"
  - "Integration tests in separate test file (tests/cycles_integration.rs) using public API only"

requirements-completed: [MANSE-03]

duration: 4min
completed: 2026-03-27
---

# Phase 4 Plan 3: Unified calculate_cycles() API Summary

**Single-entry-point calculate_cycles() API orchestrating all four fortune cycles with 28 tests (13 unit + 15 integration) covering full pipeline, 입춘/절기 boundaries, and JSON serialization**

## Performance

- **Duration:** 4 min
- **Started:** 2026-03-27T02:30:00Z
- **Completed:** 2026-03-27T02:34:00Z
- **Tasks:** 2
- **Files modified:** 3

## Accomplishments
- Implemented unified `calculate_cycles()` function orchestrating 대운/세운/월운/일운 in one call
- Added date range validation (1940-2100) at the API entry point
- Created 13 unit tests in calculate_cycles.rs covering full pipeline, 입춘 boundary, consecutive day, 절기 boundary, error cases, and serialization
- Created 15 integration tests in cycles_integration.rs using calculate_four_pillars -> calculate_cycles end-to-end pipeline
- All 4 direction combinations tested (Yang+Male, Yang+Female, Yin+Male, Yin+Female)

## Task Commits

Each task was committed atomically:

1. **Task 1: Implement calculate_cycles() unified API** - `b259353` (feat)
2. **Task 2: Integration tests for calculate_cycles() end-to-end** - `c4790d2` (test)

## Files Created/Modified
- `services/backend/crates/saju-engine/src/cycles/calculate_cycles.rs` - Unified API with 13 unit tests
- `services/backend/crates/saju-engine/tests/cycles_integration.rs` - 15 integration tests using full pipeline
- `services/backend/crates/saju-engine/src/cycles/mod.rs` - Added calculate_cycles module and re-export

## Decisions Made
- Validate reference_date range (1940-2100) at entry point to fail fast before delegating to individual cycle functions
- Use noon (12:00) as neutral time when determining saju year from reference date via determine_saju_month
- Integration tests import from public API (saju_engine::cycles::calculate_cycles) to validate real usage patterns
- Tests cover all 4 direction combinations and both range boundary extremes (1940, 2100)

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered
None

## User Setup Required
None - no external service configuration required.

## Known Stubs
None - all functions are fully implemented with real calculation logic.

## Next Phase Readiness
- Unified API ready for golden tests and edge case validation (Plan 04-04)
- Phase 5 (AI Integration) can consume calculate_cycles() for prompt context injection
- Phase 8 (Content) can use 세운+월운+일운 from CycleResult for daily/monthly fortune generation

---
*Phase: 04-advanced-cycles*
*Completed: 2026-03-27*
