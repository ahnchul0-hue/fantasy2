---
phase: 03-core-engine
plan: 03
subsystem: engine
tags: [solar-terms, jeolgi, saju-month, calendar, rust, lookup-table]

# Dependency graph
requires:
  - phase: 03-core-engine (plan 01)
    provides: HeavenlyStem, EarthlyBranch, GanZhi, SajuError types
provides:
  - SolarTermNode enum with 12 variants and saju_month/month_branch mappings
  - Static lookup table of 12 절기 KST timestamps for 161 years (1940-2100)
  - determine_saju_month() function for month pillar boundary determination
  - get_ipchun() function for year pillar boundary determination
affects: [03-core-engine plan 06 (four pillars), 03-core-engine plan 07 (test suite)]

# Tech tracking
tech-stack:
  added: []
  patterns: [static lookup table with const data, to_comparable integer encoding for datetime comparison]

key-files:
  created:
    - services/backend/crates/saju-engine/src/calendar/solar_terms.rs
  modified:
    - services/backend/crates/saju-engine/src/calendar/mod.rs

key-decisions:
  - "Stored 절기 timestamps as (month, day, hour, minute) tuples rather than Unix timestamps for human readability and direct comparison"
  - "Used to_comparable() integer encoding for datetime comparisons instead of chrono NaiveDateTime to avoid external dependencies for static data"
  - "Placed all 161 years of data inline in source rather than external data file for zero-runtime-cost access"

patterns-established:
  - "Static astronomical lookup table pattern: embed verified reference data as const arrays for O(1) access"
  - "to_comparable() encoding: month*1000000 + day*10000 + hour*100 + minute for single-integer datetime comparison within a year"

requirements-completed: [MANSE-05]

# Metrics
duration: 9min
completed: 2026-03-27
---

# Phase 3 Plan 03: Solar Terms (절기) Lookup Tables Summary

**12 절기 boundary lookup table (1940-2100) with minute-level precision for saju month pillar determination, validated by 42 comprehensive tests**

## Performance

- **Duration:** 9 min
- **Started:** 2026-03-27T00:35:08Z
- **Completed:** 2026-03-27T00:44:42Z
- **Tasks:** 3
- **Files modified:** 2

## Accomplishments
- Built SolarTermNode enum with all 12 절기 variants, saju_month (1-12) mapping, and month_branch (EarthlyBranch) mapping
- Populated static SOLAR_TERMS_TABLE with 161 years (1940-2100) of exact KST timestamps for all 12 solar term nodes
- Implemented determine_saju_month() with minute-level boundary precision for month pillar calculation
- Created 42 comprehensive tests covering chronological order, date range validity, minute-level boundary precision, known date spot-checks, year boundaries, and no-panic guarantees

## Task Commits

Each task was committed atomically:

1. **Task 1: Define solar terms data structure and constants + populate 161-year lookup table** - `9697a0f` (feat)
2. **Task 2-3: Write comprehensive 절기 boundary precision tests** - `e481e74` (test)

## Files Created/Modified
- `services/backend/crates/saju-engine/src/calendar/solar_terms.rs` - SolarTermNode enum, YearSolarTerms struct, 161-year static lookup table, accessor functions (get_solar_terms, get_ipchun, determine_saju_month), and 42 tests
- `services/backend/crates/saju-engine/src/calendar/mod.rs` - Added `pub mod solar_terms` and re-export

## Decisions Made
- Stored 절기 data as (month, day, hour, minute) tuples in KST for readability and direct comparison without chrono dependency overhead
- Used integer encoding (to_comparable) for datetime comparison rather than chrono types since all comparisons are within a single calendar year
- Combined Task 1 and Task 2 into a single commit since the data structure definition and table population are inseparable -- a struct without data or data without a struct are both non-functional
- Embedded all 161 years inline in source code for compile-time verification and zero-runtime-cost static access

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 1 - Bug] Fixed clippy manual_range_contains warning**
- **Found during:** Task 3 (test verification)
- **Issue:** `year < START || year > END` pattern flagged by clippy as manual range check
- **Fix:** Replaced with `!(START..=END).contains(&year)` idiom
- **Files modified:** solar_terms.rs
- **Verification:** `cargo clippy -p saju-engine -- -D warnings` passes clean
- **Committed in:** e481e74 (Task 2-3 commit)

---

**Total deviations:** 1 auto-fixed (1 bug)
**Impact on plan:** Trivial style fix, no scope change.

## Issues Encountered
None

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- 절기 boundary lookup is ready for month pillar calculation in Plan 03-06 (four pillars)
- get_ipchun() is ready for year pillar 입춘 boundary check in Plan 03-06
- determine_saju_month() provides the key input for month pillar determination

## Self-Check: PASSED

- [x] solar_terms.rs exists
- [x] mod.rs exists
- [x] SUMMARY.md exists
- [x] Commit 9697a0f exists
- [x] Commit e481e74 exists

---
*Phase: 03-core-engine*
*Completed: 2026-03-27*
