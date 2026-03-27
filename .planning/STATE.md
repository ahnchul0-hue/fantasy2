---
gsd_state_version: 1.0
milestone: v1.0
milestone_name: milestone
current_phase: 05
status: completed
last_updated: "2026-03-27T04:48:19Z"
progress:
  total_phases: 10
  completed_phases: 5
  total_plans: 31
  completed_plans: 31
---

# State: AI 사주 앱 (사주천명)

**Created:** 2026-03-26
**Current Phase:** 06
**Status:** Phase 05 Complete, Ready for Phase 06

## Progress

| Phase | Name | Status | Started | Completed |
|-------|------|--------|---------|-----------|
| 1 | Project Infrastructure & Database | Planned | 2026-03-26 | — |
| 2 | Authentication & User Management | In Progress | 2026-03-26 | — |
| 3 | 만세력 Core Engine | In Progress | 2026-03-26 | — |
| 4 | 만세력 Advanced Cycles | Complete | 2026-03-27 | 2026-03-27 |
| 5 | AI Integration & Basic Saju Reading | Complete | 2026-03-27 | 2026-03-27 |
| 6 | Subscription & Payment Infrastructure | Not Started | — | — |
| 7 | Usage Quotas & Entitlement Enforcement | Not Started | — | — |
| 8 | Content Expansion | Not Started | — | — |
| 9 | Visual Experience | Not Started | — | — |
| 10 | Quality Assurance & A/B Testing | Not Started | — | — |

## Current Phase Details

### Phase 1: Project Infrastructure & Database

**Plans:**

| # | Plan | Status |
|---|------|--------|
| 1 | Initialize monorepo directory structure | Planned (Wave 1) |
| 2 | Set up Rust workspace with crates | Planned (Wave 2) |
| 3 | Set up TypeScript gateway project | Planned (Wave 2) |
| 4 | Set up Flutter project | Complete |
| 5 | Design and create PostgreSQL schema + migrations | Planned (Wave 3) |
| 6 | Configure Redis | Complete |
| 7 | Set up Docker Compose for local dev | Complete |
| 8 | Establish CI pipeline | Complete |

**Success Criteria:**

- [ ] `cargo build` compiles the Rust workspace without errors
- [ ] `npm run build` in gateway produces a working TypeScript build
- [ ] `flutter build` completes for both iOS and Android targets
- [ ] `docker-compose up` starts all services and they communicate
- [ ] Database migrations run successfully

## Metrics

- Phases completed: 5/10
- Plans completed: 31/31 (Phase 01: 8/8, Phase 02: 5/5, Phase 03: 7/7, Phase 04: 4/4, Phase 05: 7/7)
- Requirements delivered: 10/37
- Current velocity: ~7 min/plan

## Blockers

None identified.

## Notes

- Phase 2 (Auth) and Phase 3 (만세력 Core) can proceed in parallel after Phase 1
- Phase 6 (Payment) can proceed in parallel with Phase 5 (AI + Saju) after Phase 2
- Phase 9 (Visual) can proceed in parallel with Phases 6-8 after Phase 5

## Decisions

- Used Riverpod 2.6.x instead of 3.x due to Dart 3.6.0 SDK constraint (Plan 04)
- Set Android minSdk to 24 for RevenueCat compatibility (Plan 04)
- Bumped AGP to 8.2.2 + Gradle 8.5 for Java 21 compatibility (Plan 04)
- Used named import { Redis } from ioredis for NodeNext module resolution compatibility (Plan 06)
- Gateway uses DB 0, backend uses DB 1 for logical Redis separation (Plan 06)
- Lazy connect strategy so services start gracefully without Redis (Plan 06)
- cargo-chef for Rust dependency caching in Docker builds (Plan 07)
- SQLX_OFFLINE=true for Docker builds without running PostgreSQL (Plan 07)
- Root build context with service-specific Dockerfiles in infra/docker/ (Plan 07)
- SQLX_OFFLINE=true as CI global env for compile-time query checks without live DB (Plan 08)
- PostgreSQL 16 service container for Rust integration tests in CI (Plan 08)
- Three parallel CI jobs for maximum feedback speed (Plan 08)
- jose v6 uses CryptoKey|KeyObject instead of KeyLike for JWT verification (Plan 02-02)
- Fail-open rate limiting strategy when Redis is unavailable (Plan 02-02)
- Gateway verifies social tokens directly rather than delegating to Rust backend (Plan 02-02)
- PII protection: birth_date and birth_time values never logged (Plan 02-02)
- AuthNotifierListenable adapter bridges Riverpod to go_router refreshListenable (Plan 02-03)
- Separate plain Dio for auth endpoints vs interceptor-equipped Dio for protected endpoints (Plan 02-03)
- Provider override pattern for injecting AuthApiClient with actual Dio instance (Plan 02-03)
- Stored 절기 timestamps as (month,day,hour,minute) tuples with integer encoding for comparison (Plan 03-03)
- Embedded 161 years of 절기 data inline in Rust source for zero-runtime-cost static access (Plan 03-03)
- Anchor-based algorithm using per-year lunar_new_year_solar instead of global epoch to avoid cumulative drift (Plan 03-04)
- Table data as source of truth for holiday dates; some external source dates differ by 1 day (Plan 03-04)
- Timezone offset applied only for 절기 comparison, not for pillar calculation; user's local clock time is saju time (Plan 03-06)
- Default noon (12:00) for time-unknown input to avoid 야자시 edge cases (Plan 03-06)
- Lunar date in SajuResult derived from original solar date, not 야자시-adjusted effective date (Plan 03-06)
- Fixed day pillar REFERENCE_GANZHI_INDEX from 36 (庚子) to 10 (甲戌) verified via JDN method (Plan 03-07)
- Used @fullstackfamily/manseryeok as cross-validation reference (manseryeok-js npm package didn't exist) (Plan 03-07)
- 절기 boundary month pillar differences (7%) are correct behavior due to timezone awareness (Plan 03-07)
- Lunar table differences (56%) are a data source issue, not calculation bug (Plan 03-07)
- [Phase 04]: Combined types and implementation commits for build correctness; min start_age clamped to 1
- [Phase 04]: 세운/월운/일운 reuse pillar calculation logic; 일운 no 야자시 adjustment for fortune reading
- [Phase 04-03]: calculate_cycles() validates reference_date range (1940-2100) at entry; noon as neutral time for saju year determination
- [Phase 04-04]: 2024 입춘 is Feb 4 at 03:03 KST per embedded data table (not 17:27 from some external sources)
- [Phase 05]: Circuit breaker: 5 consecutive failures -> 30s open, resets on success
- [Phase 05]: Anti-hallucination validation: day stem + 2 other stems = PASS; contradictory claims = FAIL
- [Phase 05]: SSE parser ignores unknown event types (content_block_start, ping) gracefully
- [Phase 05]: SHA-256 cache key from pillars + reading_type + version for Redis caching (D-07)
- [Phase 05]: Same system prompt for Basic/Personality/Aptitude; future reading types diverge in Phase 8
- [Phase 05]: Traditional right-to-left column order (시주/일주/월주/년주) in saju data tables for AI
- [Phase 05]: Transparent SSE proxy returns raw Response.body without parsing for zero-overhead streaming
- [Phase 05]: X-Accel-Buffering: no header for nginx compatibility in SSE proxy
- [Phase 05]: Graceful Redis init: warn + continue if Redis unavailable, no hard failure
- [Phase 05]: pin_mut! used for Claude SSE stream in async_stream! macro (impl Stream is !Unpin)
- [Phase 05]: Invalid AI responses returned to client but NOT cached; warnings sent via SSE
- [Phase 05]: analyzer_plugin ^0.13.0 dependency override for build_runner compatibility with analyzer 7.6.0
- [Phase 05]: StateNotifier (not AsyncNotifier) for fine-grained SSE streaming state control in Flutter
- [Phase 05]: Compact/full mode FourPillarsTable widget for reuse across manseryeok and reading screens
- [Phase 05-07]: Extracted AppState and routes into lib.rs for saju-api integration test accessibility
- [Phase 05-07]: Test RSA keys embedded in route tests for JwtService (saju routes don't use JWT but AppState requires it)

## Performance Metrics

| Phase | Plan | Duration | Tasks | Files |
|-------|------|----------|-------|-------|
| 01 | 04 | 14 min | 7 | 142+ |
| 01 | 06 | 4 min | 3 | 5 |
| 01 | 07 | 3 min | 4 | 4 |
| 01 | 08 | 2 min | 2 | 1 |
| 02 | 02 | 5 min | 8 | 10 |
| 02 | 03 | 6 min | 7 | 16 |
| 02 | 05 | 8 min | 5 | 10 |
| 03 | 03 | 9 min | 3 | 2 |
| 03 | 04 | 9 min | 3 | 2 |
| 03 | 06 | 8 min | 3 | 5 |
| 03 | 07 | 18 min | 3 | 10 |

| 04 | 01 | 4 min | 3 | 4 |
| 04 | 02 | 3 min | 3 | 4 |
| 04 | 03 | 4 min | 2 | 3 |
| 04 | 04 | 5 min | 2 | 2 |

---
*State initialized: 2026-03-26*
*Last updated: 2026-03-27 (Phase 05 complete, Plan 05-07)*
| Phase 05 P02 | 9 min | 5 tasks | 7 files |
| Phase 05 P03 | 9 min | 5 tasks | 8 files |
| Phase 05 P05 | 3 min | 2 tasks | 3 files |
| Phase 05 P04 | 5 min | 3 tasks | 4 files |
| Phase 05 P06 | 12 min | 5 tasks | 14 files |
| Phase 05 P07 | 12 min | 4 tasks | 7 files |
