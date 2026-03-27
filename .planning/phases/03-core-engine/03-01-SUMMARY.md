---
phase: 03-core-engine
plan: 01
subsystem: engine
tags: [rust, saju, ganzhi, heavenly-stems, earthly-branches, five-elements, yinyang, four-pillars]

# Dependency graph
requires:
  - phase: 01-project-infrastructure-database
    provides: Rust workspace with saju-engine crate
provides:
  - HeavenlyStem enum (10 variants) with index/element/yinyang/Display
  - EarthlyBranch enum (12 variants) with index/element/yinyang/Display
  - FiveElement enum (5 variants) with korean_name/Display
  - YinYang enum with korean_name/Display
  - GanZhi struct with from_index/index/is_valid (60-cycle CRT)
  - FourPillars struct (year/month/day/hour GanZhi)
  - LunarDate struct (year/month/day/is_leap_month)
  - SajuResult struct combining pillars + dates + timezone
  - SajuError enum with thiserror
  - 32 unit tests covering all types
affects: [03-02-lunar-tables, 03-03-solar-lunar-conversion, 03-04-solar-terms, 03-05-yajasi, 03-06-timezone, 03-07-four-pillars]

# Tech tracking
tech-stack:
  added: [serde, chrono, thiserror]
  patterns: [const-array-indexed-enums, crt-modular-arithmetic, korean-hanja-display-trait]

key-files:
  created:
    - services/backend/crates/saju-engine/src/calendar/types.rs
  modified:
    - services/backend/crates/saju-engine/src/calendar/mod.rs

key-decisions:
  - "Korean romanization for enum variant names (Gap/Eul/Byeong) not pinyin (Jia/Yi/Bing)"
  - "CRT formula (6*s - 5*b) % 60 for GanZhi index computation"
  - "is_multiple_of(2) for yin-yang parity check (nightly feature stabilized)"
  - "Combined T3+T4 since FiveElement/YinYang must precede stems (dependency ordering)"

patterns-established:
  - "const STEMS/BRANCHES arrays for O(1) from_index lookup"
  - "Display trait outputs hanja characters (甲/乙/丙)"
  - "korean_name() method for hangul output (갑/을/병)"
  - "Comprehensive test coverage pattern for enum types"

requirements-completed: [MANSE-01]

# Metrics
duration: 5min
completed: 2026-03-26
---

# Plan 03-01: Core Types and 60 Ganzhi System Summary

**All foundational saju types defined in Rust: 10 HeavenlyStem, 12 EarthlyBranch, 5 FiveElement, YinYang, GanZhi with 60-cycle CRT math, FourPillars, LunarDate, SajuResult, and SajuError with 32 passing unit tests**

## Performance

- **Duration:** 5 min (types were already committed; verified + documented)
- **Started:** 2026-03-26
- **Completed:** 2026-03-26
- **Tasks:** 4
- **Files modified:** 2

## Accomplishments
- Complete type vocabulary for the entire saju engine (all subsequent plans import from here)
- 60 GanZhi cycle with CRT-based index computation verified for all 60 pairs
- Korean (hangul) and Chinese (hanja) display for all types
- 32 unit tests covering index round-trips, element mappings, yinyang, display, error messages

## Task Commits

Each task was committed atomically:

1. **Task 1: Define HeavenlyStem enum** - `10f16ab` (feat)
2. **Task 2: Define EarthlyBranch enum** - `0572d20` (feat)
3. **Task 3+4: Define GanZhi/FourPillars/LunarDate/SajuResult/SajuError + wire module + tests** - `d55515f` (feat)

## Files Created/Modified
- `services/backend/crates/saju-engine/src/calendar/types.rs` - 888 lines: all core types with tests
- `services/backend/crates/saju-engine/src/calendar/mod.rs` - Module declaration with pub use

## Decisions Made
- Korean romanization for enum names (Gap, Eul, Byeong) instead of pinyin to match Korean saju terminology
- CRT formula `(6*s - 5*b) % 60` for computing 60-cycle index from stem/branch pair
- FiveElement and YinYang defined before HeavenlyStem/EarthlyBranch since they are dependencies
- `is_valid()` method on GanZhi to detect parity-mismatched (invalid) stem-branch combinations

## Deviations from Plan

None - plan executed as written. Tasks 3 and 4 were combined in a single commit since defining FiveElement/YinYang/GanZhi/result types and wiring the module + tests were done together.

## Issues Encountered
None

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- All types are importable via `use saju_engine::calendar::{HeavenlyStem, EarthlyBranch, GanZhi, ...}`
- `SajuError` is ready for use by lunar data tables (Plan 03-02) and conversion functions
- `LunarDate` struct ready for lunar calendar module
- Ready for Plan 03-02 (Lunar Calendar Lookup Tables)

## Self-Check: PASSED
- [x] `services/backend/crates/saju-engine/src/calendar/types.rs` exists (888 lines)
- [x] `services/backend/crates/saju-engine/src/calendar/mod.rs` exists
- [x] Commit `10f16ab` exists
- [x] Commit `0572d20` exists
- [x] Commit `d55515f` exists
- [x] `cargo test -p saju-engine -- types` passes (32 tests)
- [x] `cargo clippy -p saju-engine -- -D warnings` passes

---
*Phase: 03-core-engine*
*Completed: 2026-03-26*
