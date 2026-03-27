---
phase: 04-advanced-cycles
plan: 01
subsystem: engine
tags: [saju, ganzhi, major-cycle, fortune-cycle, rust]

requires:
  - phase: 03-core-engine
    provides: FourPillars, GanZhi, HeavenlyStem, EarthlyBranch, solar_terms, determine_saju_month
provides:
  - Gender enum for 대운 direction input
  - CycleDirection (Forward/Reverse) enum
  - MajorCycle struct (ganzhi, start_age, end_age, sequence)
  - AnnualCycle, MonthlyCycle, DailyCycle, CycleResult types
  - calculate_major_cycles() public API
  - determine_direction() helper
affects: [04-02-plan, 05-ai-integration, 08-content-expansion]

tech-stack:
  added: []
  patterns: [cycles module mirroring pillars module structure, direction-based GanZhi sequence generation]

key-files:
  created:
    - services/backend/crates/saju-engine/src/cycles/types.rs
    - services/backend/crates/saju-engine/src/cycles/mod.rs
    - services/backend/crates/saju-engine/src/cycles/major_cycle.rs
  modified:
    - services/backend/crates/saju-engine/src/lib.rs

key-decisions:
  - "Combined types and implementation in T1 commit since mod.rs must reference major_cycle module for build"
  - "Minimum start_age clamped to 1 (never 0) following traditional 대운 practice"
  - "Generated 8 대운 periods per person covering approximately ages 0-80+"

patterns-established:
  - "cycles/ module structure parallel to pillars/ with types.rs + calculation modules"
  - "Direction-based GanZhi advancement using modular arithmetic on 60-cycle indices"

requirements-completed: [MANSE-03]

duration: 4min
completed: 2026-03-27
---

# Phase 4 Plan 1: Cycle Types and 대운 Calculation Summary

**Gender-aware 대운 (major luck cycle) engine with direction rule, start-age from 절기 boundary distance, and 10-year GanZhi sequence generation**

## Performance

- **Duration:** 4 min
- **Started:** 2026-03-27T01:54:13Z
- **Completed:** 2026-03-27T01:58:00Z
- **Tasks:** 3
- **Files modified:** 4

## Accomplishments
- Defined all fortune cycle types (Gender, CycleDirection, MajorCycle, AnnualCycle, MonthlyCycle, DailyCycle, CycleResult)
- Implemented 대운 calculation with correct direction rule (양년남/음년여=순행, 음년남/양년여=역행)
- 대운 start age from days-to-절기-boundary / 3 with traditional rounding rules
- 32 passing unit tests covering direction, start age, GanZhi sequence, integration, and edge cases

## Task Commits

Each task was committed atomically:

1. **Task 1: Define cycle types + module structure** - `9783ac0` (feat)
2. **Task 2: Implementation included in T1** - (combined with T1 for build correctness)
3. **Task 3: Unit tests for 대운** - `0141f9e` (test)

## Files Created/Modified
- `services/backend/crates/saju-engine/src/cycles/types.rs` - Gender, CycleDirection, MajorCycle, AnnualCycle, MonthlyCycle, DailyCycle, CycleResult structs
- `services/backend/crates/saju-engine/src/cycles/mod.rs` - Module registration for cycles
- `services/backend/crates/saju-engine/src/cycles/major_cycle.rs` - 대운 calculation with determine_direction, calculate_start_age, days_to_jeolgi_boundary, generate_major_cycle_sequence, calculate_major_cycles
- `services/backend/crates/saju-engine/src/lib.rs` - Added cycles module

## Decisions Made
- Combined T1 (types) and T2 (implementation) into a single commit because mod.rs must reference major_cycle module for compilation
- Minimum start_age clamped to 1 following traditional practice (대운 never starts at age 0)
- 8 대운 periods generated per person, covering approximately ages 0-80+
- Used abs() for day counting to handle both forward and reverse directions uniformly

## Deviations from Plan

None - plan executed as written. T1 and T2 were merged into a single commit for build correctness (mod.rs references major_cycle module).

## Issues Encountered
None

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- 대운 calculation ready for use by 세운/월운/일운 (Plan 04-02)
- CycleResult aggregation struct ready for the integrated calculate_cycles() API (Plan 04-03/04-04)
- Types ready for AI prompt injection (Phase 5)

---
*Phase: 04-advanced-cycles*
*Completed: 2026-03-27*
