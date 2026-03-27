---
phase: 03-core-engine
plan: 06
subsystem: saju-engine
tags: [timezone, kst, jst, four-pillars, saju, integration, chrono]

requires:
  - phase: 03-core-engine/plan-04
    provides: lunar-solar bidirectional conversion
  - phase: 03-core-engine/plan-05
    provides: individual pillar calculation modules (year, month, day, hour)

provides:
  - KoreanTimezone enum with historical KST/JST period detection
  - adjust_to_kst_for_solar_terms() for timezone-aware 절기 comparison
  - calculate_four_pillars(BirthDateTime) -> Result<SajuResult, SajuError> main entry point
  - Full integration of all pillar calculations with timezone, 야자시, lunar/solar support

affects: [04-advanced-cycles, 05-ai-integration, saju-api-endpoints]

tech-stack:
  added: []
  patterns:
    - "BirthDateTime input normalization pipeline (lunar->solar, timezone, 야자시)"
    - "Timezone offset adjustment only for 절기 comparison, not for pillar calculation"

key-files:
  created:
    - services/backend/crates/saju-engine/src/calendar/timezone.rs
    - services/backend/crates/saju-engine/src/pillars/four_pillars.rs
  modified:
    - services/backend/crates/saju-engine/src/calendar/mod.rs
    - services/backend/crates/saju-engine/src/pillars/mod.rs
    - services/backend/crates/saju-engine/src/calendar/lunar_solar.rs

key-decisions:
  - "Timezone offset applied only for 절기 comparison, not for day/hour pillar calculation (user's local clock time is the saju time)"
  - "Default noon (12:00) for time-unknown input to avoid edge cases near midnight for 절기/입춘"
  - "Lunar date in SajuResult always derived from original solar date, not from 야자시-adjusted effective date"

patterns-established:
  - "Pipeline pattern: normalize input -> timezone -> 야자시 -> 절기 -> year -> month -> day -> hour -> lunar -> package"
  - "Integration function as single entry point re-exporting from pillars module"

requirements-completed: [MANSE-01, MANSE-04, MANSE-05, MANSE-06]

duration: 8min
completed: 2026-03-27
---

# Plan 03-06: KST/JST Timezone + Four Pillars Integration Summary

**Historical Korean timezone handling (JST/KST+8:30/KST+9) with `calculate_four_pillars()` integration function orchestrating all pillar calculations, 야자시, and lunar/solar conversion**

## Performance

- **Duration:** 8 min
- **Started:** 2026-03-27T01:05:58Z
- **Completed:** 2026-03-27T01:13:58Z
- **Tasks:** 3
- **Files modified:** 5

## Accomplishments

- KoreanTimezone enum correctly identifies JST (pre-1954), KST+8:30 (1954-1961), and KST+9 (post-1961) periods for any date 1940-2100
- `adjust_to_kst_for_solar_terms()` adds 30 minutes to birth time during KST+8:30 period for accurate 절기 boundary comparison
- `calculate_four_pillars(BirthDateTime) -> Result<SajuResult, SajuError>` as the complete main entry point handling solar/lunar input, timezone, 야자시, time-unknown, with 311 total passing tests across the engine

## Task Commits

Each task was committed atomically:

1. **Task 1: Implement KST/JST historical timezone handling** - `50dbb8b` (feat)
2. **Task 2: Build calculate_four_pillars() integration function** - `8a704c7` (feat)
3. **Task 3: Integration tests for complete four pillars calculation** - `164a4e1` (test)

## Files Created/Modified

- `services/backend/crates/saju-engine/src/calendar/timezone.rs` - KoreanTimezone enum, for_date(), adjust_to_kst_for_solar_terms() with 20 tests
- `services/backend/crates/saju-engine/src/pillars/four_pillars.rs` - calculate_four_pillars() integration function with 64 tests
- `services/backend/crates/saju-engine/src/calendar/mod.rs` - Added timezone module export
- `services/backend/crates/saju-engine/src/pillars/mod.rs` - Added four_pillars module and re-export
- `services/backend/crates/saju-engine/src/calendar/lunar_solar.rs` - Fixed clippy needless_borrow warning

## Decisions Made

- Timezone offset is applied only for 절기 (solar term) boundary comparison. The user's local clock time is used directly for day/hour pillar calculation. This matches traditional saju practice where the birth time as recorded on the clock is the relevant time.
- Default time for time-unknown input is noon (12:00) to avoid 야자시 edge cases and provide safe middle-of-day 절기 comparison.
- Lunar date in SajuResult is derived from the original solar date, not from the 야자시-adjusted effective date. This preserves the actual birth date for display purposes.

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Fixed clippy needless_borrow in lunar_solar.rs**
- **Found during:** Task 3 (running verification clippy check)
- **Issue:** Pre-existing `&year_info` created unnecessary double reference since `year_info` is already `&LunarYearInfo`
- **Fix:** Changed `&year_info` to `year_info` on line 88
- **Files modified:** services/backend/crates/saju-engine/src/calendar/lunar_solar.rs
- **Verification:** `cargo clippy -p saju-engine -- -D warnings` passes with 0 errors
- **Committed in:** 164a4e1 (Task 3 commit)

---

**Total deviations:** 1 auto-fixed (1 blocking)
**Impact on plan:** Minimal - pre-existing clippy warning in adjacent file, required for verification pass.

## Issues Encountered

- Missing `use chrono::Timelike` import in four_pillars.rs caused compilation error for `.hour()` and `.minute()` calls on NaiveTime. Fixed immediately during Task 2.

## Known Stubs

None - all functionality is fully wired with no placeholder data.

## User Setup Required

None - no external service configuration required.

## Next Phase Readiness

- The saju engine now has a complete public API: `calculate_four_pillars(BirthDateTime) -> Result<SajuResult>`
- Plan 03-07 (if any remaining) can build on this for advanced cycle calculations
- Phase 04 (Advanced Cycles - 대운/세운) can directly use the SajuResult from this function
- Phase 05 (AI Integration) can feed SajuResult into prompt templates for Claude API interpretation

---
*Phase: 03-core-engine*
*Completed: 2026-03-27*
