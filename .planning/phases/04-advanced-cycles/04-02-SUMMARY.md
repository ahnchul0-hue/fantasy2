---
phase: 04-advanced-cycles
plan: 02
subsystem: engine
tags: [saju, ganzhi, annual-cycle, monthly-cycle, daily-cycle, fortune-cycle, rust]

requires:
  - phase: 04-advanced-cycles
    provides: CycleDirection, MajorCycle, AnnualCycle, MonthlyCycle, DailyCycle types from plan 01
  - phase: 03-core-engine
    provides: calculate_month_pillar (年上起月法), calculate_day_pillar, determine_saju_month, GanZhi
provides:
  - calculate_annual_cycle() - year GanZhi from (year-4)%60
  - calculate_monthly_cycle_from_parts() - month GanZhi from year stem + saju month
  - calculate_monthly_cycle_for_date() - month GanZhi for any solar date
  - calculate_daily_cycle() - day GanZhi reusing day pillar algorithm
affects: [04-03-plan, 04-04-plan, 05-ai-integration, 08-content-expansion]

tech-stack:
  added: []
  patterns: [cycle functions reuse pillar calculation logic, deterministic calendar-based cycles]

key-files:
  created:
    - services/backend/crates/saju-engine/src/cycles/annual_cycle.rs
    - services/backend/crates/saju-engine/src/cycles/monthly_cycle.rs
    - services/backend/crates/saju-engine/src/cycles/daily_cycle.rs
  modified:
    - services/backend/crates/saju-engine/src/cycles/mod.rs

key-decisions:
  - "세운 uses (year-4)%60 without 입춘 boundary; caller decides saju-year vs calendar year"
  - "월운 reuses calculate_month_pillar directly for consistent 年上起月法 logic"
  - "일운 reuses calculate_day_pillar without 야자시 adjustment for fortune reading"
  - "calculate_monthly_cycle_for_date uses noon as default time for 절기 determination"

patterns-established:
  - "Cycle calculation functions delegate to pillar functions for DRY principle"
  - "Two-level API: low-level from_parts() and high-level for_date() functions"

requirements-completed: [MANSE-03]

duration: 3min
completed: 2026-03-27
---

# Phase 4 Plan 2: 세운/월운/일운 Cycle Calculation Summary

**Deterministic annual/monthly/daily fortune cycle functions reusing pillar logic with 26 tests covering 절기 boundaries and 60-cycle periodicity**

## Performance

- **Duration:** 3 min
- **Started:** 2026-03-27T01:58:00Z
- **Completed:** 2026-03-27T02:01:00Z
- **Tasks:** 3
- **Files modified:** 4

## Accomplishments
- Implemented 세운 (annual cycle) with (year-4)%60 formula and 8 tests
- Implemented 월운 (monthly cycle) with both low-level and date-based APIs, 10 tests
- Implemented 일운 (daily cycle) reusing day pillar algorithm, 8 tests
- All 26 new tests pass alongside existing 32 대운 tests (58 total cycle tests)

## Task Commits

Each task was committed atomically:

1. **Task 1: 세운 (annual luck cycle)** - `82695ff` (feat)
2. **Task 2: 월운 (monthly luck cycle)** - `52dda6b` (feat)
3. **Task 3: 일운 (daily luck cycle)** - `8472de3` (feat)

## Files Created/Modified
- `services/backend/crates/saju-engine/src/cycles/annual_cycle.rs` - calculate_annual_cycle() with (year-4)%60
- `services/backend/crates/saju-engine/src/cycles/monthly_cycle.rs` - calculate_monthly_cycle_from_parts() and calculate_monthly_cycle_for_date()
- `services/backend/crates/saju-engine/src/cycles/daily_cycle.rs` - calculate_daily_cycle() reusing day pillar
- `services/backend/crates/saju-engine/src/cycles/mod.rs` - All four cycle modules registered

## Decisions Made
- 세운 uses raw (year-4)%60 formula; caller decides whether to pass saju-adjusted year vs calendar year
- 월운 reuses calculate_month_pillar directly via 年上起月法 for consistent logic
- 일운 deliberately does NOT apply 야자시 adjustment (fortune reading uses calendar date, not birth chart rules)
- calculate_monthly_cycle_for_date uses noon (12:00) as default time for 절기 boundary determination

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered
None

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- All four fortune cycles implemented: 대운, 세운, 월운, 일운
- Ready for integrated calculate_cycles() API (Plan 04-03/04-04)
- Ready for AI prompt injection in Phase 5

---
*Phase: 04-advanced-cycles*
*Completed: 2026-03-27*
