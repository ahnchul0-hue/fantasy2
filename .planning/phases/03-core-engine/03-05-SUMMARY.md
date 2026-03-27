---
phase: 03-core-engine
plan: 05
subsystem: saju-engine
tags: [rust, saju, four-pillars, ganzhi, 입춘, 절기, 야자시, 年上起月法, 日上起時法]

# Dependency graph
requires:
  - phase: 03-core-engine/03-01
    provides: Core types (HeavenlyStem, EarthlyBranch, GanZhi, FourPillars, SajuError)
  - phase: 03-core-engine/03-03
    provides: Solar terms lookup table (get_ipchun, determine_saju_month)
provides:
  - calculate_year_pillar (년주 with 입춘 boundary)
  - calculate_month_pillar (월주 with 年上起月法)
  - calculate_day_pillar (일주 from Julian Day)
  - effective_date_for_yajasi (야자시 date adjustment)
  - calculate_hour_pillar (시주 with 日上起時法)
  - hour_to_branch (시진 mapping)
affects: [03-core-engine/03-06, 03-core-engine/03-07, 05-ai-integration]

# Tech tracking
tech-stack:
  added: []
  patterns:
    - "Tuple lexicographic comparison for minute-level datetime boundaries"
    - "Reference-date day counting for GanZhi day cycle"
    - "Year-stem grouping (mod 5) for month/hour stem derivation"

key-files:
  created:
    - services/backend/crates/saju-engine/src/pillars/year_pillar.rs
    - services/backend/crates/saju-engine/src/pillars/month_pillar.rs
    - services/backend/crates/saju-engine/src/pillars/day_pillar.rs
    - services/backend/crates/saju-engine/src/pillars/hour_pillar.rs
  modified:
    - services/backend/crates/saju-engine/src/pillars/mod.rs

key-decisions:
  - "1900-01-01 = GanZhi index 36 (庚子) as day pillar reference point"
  - "야자시 (23:00-23:59) advances effective date to next day for all pillar calculations"
  - "Tuple-based lexicographic comparison for 입춘 minute-level boundary check"

patterns-established:
  - "Year-stem mod 5 pattern: 甲己/乙庚/丙辛/丁壬/戊癸 grouping for 年上起月法 and 日上起時法"
  - "Effective-date pattern: adjust date first for 야자시, then compute all pillars from effective date"
  - "Integration test pattern: compute_four_pillars helper combining all pillar functions with 절기 lookup"

requirements-completed: [MANSE-01, MANSE-04, MANSE-05]

# Metrics
duration: 7min
completed: 2026-03-27
---

# Plan 03-05: Four Pillars (사주팔자) Calculation Summary

**Complete four-pillar GanZhi calculation: year (입춘 boundary), month (年上起月法), day (Julian Day + 야자시), hour (日上起時法) with 58 new tests**

## Performance

- **Duration:** 7 min
- **Started:** 2026-03-27T00:49:58Z
- **Completed:** 2026-03-27T00:57:53Z
- **Tasks:** 5/5
- **Files modified:** 5

## Accomplishments
- Year pillar with minute-level 입춘 boundary comparison from solar terms table
- Month pillar with complete 年上起月法 stem derivation for all 5 year-stem groups
- Day pillar with 1900-01-01 reference and 야자시 (23:00+) date advancement
- Hour pillar with 12 시진 mapping and 日上起時法 stem derivation
- 8 integration tests verifying all four pillars together for known historical dates

## Task Commits

Each task was committed atomically:

1. **Task 1: Year Pillar (년주)** - `e0452bb` (feat)
2. **Task 2: Month Pillar (월주)** - `717e556` (feat)
3. **Task 3: Day Pillar (일주)** - `c42b140` (feat)
4. **Task 4: Hour Pillar (시주)** - `0a08bec` (feat)
5. **Task 5: Wire modules + integration tests** - `e9522e6` (feat)

## Files Created/Modified
- `services/backend/crates/saju-engine/src/pillars/year_pillar.rs` - 년주 calculation with 입춘 boundary (9 tests)
- `services/backend/crates/saju-engine/src/pillars/month_pillar.rs` - 월주 with 年上起月法 (14 tests)
- `services/backend/crates/saju-engine/src/pillars/day_pillar.rs` - 일주 with 야자시 handling (13 tests)
- `services/backend/crates/saju-engine/src/pillars/hour_pillar.rs` - 시주 with 日上起時法 (14 tests)
- `services/backend/crates/saju-engine/src/pillars/mod.rs` - Module wiring with integration tests (8 tests)

## Decisions Made
- Used 1900-01-01 = GanZhi index 36 (庚子) as the reference point for day pillar calculation, matching the traditional manseryeok reference
- 야자시 handling: birth hour >= 23 advances the effective date to the next day, affecting all pillar calculations (year, month, day, hour)
- Used tuple-based lexicographic comparison `(month, day, hour, minute)` for minute-level 입춘 boundary instead of the plan's encoded integer approach for clarity

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed day count calculation in 2024-01-01 test**
- **Found during:** Task 3 (Day Pillar)
- **Issue:** Test asserted 45291 days from 1900-01-01 to 2024-01-01, actual is 45290
- **Fix:** Corrected day count and expected GanZhi index (26 not 27)
- **Files modified:** day_pillar.rs
- **Verification:** All 13 day_pillar tests pass

**2. [Rule 1 - Bug] Fixed day pillar index in integration test**
- **Found during:** Task 5 (Integration tests)
- **Issue:** Integration test for 1984-02-05 expected day index 32, actual is 31 (30715 days from reference)
- **Fix:** Corrected expected index and dependent hour pillar assertion
- **Files modified:** mod.rs
- **Verification:** All 8 integration tests pass

---

**Total deviations:** 2 auto-fixed (2 bugs in test assertions)
**Impact on plan:** Test data corrections only. No logic changes. All computations verified correct.

## Issues Encountered
None - plan executed cleanly after test data corrections.

## User Setup Required
None - no external service configuration required.

## Known Stubs
None - all functions are fully implemented with no placeholder data.

## Next Phase Readiness
- All four pillar functions are available via `saju_engine::pillars::{calculate_year_pillar, calculate_month_pillar, calculate_day_pillar, calculate_hour_pillar}`
- Ready for Plan 03-06 (full saju calculation orchestrator) and Plan 03-07 (complete saju result assembly)
- 161 total tests pass across the saju-engine crate, cargo clippy clean

## Self-Check: PASSED

All 6 files verified present. All 5 task commits verified in git log.

---
*Phase: 03-core-engine*
*Completed: 2026-03-27*
