---
gsd_state_version: 1.0
milestone: v1.0
milestone_name: milestone
current_phase: 03
status: executing
last_updated: "2026-03-27T00:43:00Z"
progress:
  total_phases: 10
  completed_phases: 2
  total_plans: 20
  completed_plans: 15
---

# State: AI 사주 앱 (사주천명)

**Created:** 2026-03-26
**Current Phase:** 03
**Status:** Executing Phase 03

## Progress

| Phase | Name | Status | Started | Completed |
|-------|------|--------|---------|-----------|
| 1 | Project Infrastructure & Database | Planned | 2026-03-26 | — |
| 2 | Authentication & User Management | In Progress | 2026-03-26 | — |
| 3 | 만세력 Core Engine | In Progress | 2026-03-26 | — |
| 4 | 만세력 Advanced Cycles | Not Started | — | — |
| 5 | AI Integration & Basic Saju Reading | Not Started | — | — |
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

- Phases completed: 2/10
- Plans completed: 15/20 (Phase 01: 8/8, Phase 02: 5/5, Phase 03: 2/7)
- Requirements delivered: 0/37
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
- Korean romanization for enum names (Gap/Eul/Byeong) over pinyin (Plan 03-01)
- CRT formula (6*s - 5*b) % 60 for GanZhi 60-cycle index computation (Plan 03-01)
- Expanded YearEntry structs over bit-packed u32 for lunar data verifiability (Plan 03-02)
- Const fn table construction for zero runtime overhead (Plan 03-02)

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
| 03 | 01 | 5 min | 4 | 2 |
| 03 | 02 | 8 min | 3 | 2 |

---
*State initialized: 2026-03-26*
*Last updated: 2026-03-27 (Plan 03-02 complete)*
