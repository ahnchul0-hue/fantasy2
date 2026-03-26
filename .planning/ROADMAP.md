# Roadmap: AI 사주 앱 (사주천명)

**Created:** 2026-03-26
**Granularity:** fine (10 phases, 5-10 plans each)
**Total v1 Requirements:** 37
**Core Dependency:** 만세력 engine is the foundational dependency for all saju features

## Phase Overview

| Phase | Name | Requirements | Depends On |
|-------|------|-------------|------------|
| 1 | Project Infrastructure & Database | — (infrastructure) | None |
| 2 | Authentication & User Management | AUTH-01..04 | Phase 1 |
| 3 | 만세력 Core Engine | MANSE-01, MANSE-02, MANSE-04, MANSE-05, MANSE-06 | Phase 1 |
| 4 | 만세력 Advanced Cycles | MANSE-03 | Phase 3 |
| 5 | AI Integration & Basic Saju Reading | SAJU-01, SAJU-05, SAJU-06, SAJU-07 | Phase 2, Phase 4 |
| 6 | Subscription & Payment Infrastructure | PAY-01..04, PAY-07, PAY-08 | Phase 2 |
| 7 | Usage Quotas & Entitlement Enforcement | PAY-05, PAY-06, PAY-09 | Phase 6 |
| 8 | Content Expansion | SAJU-02, SAJU-03, SAJU-04, QNST-01, QNST-02, QNST-03 | Phase 5, Phase 7 |
| 9 | Visual Experience | UX-01, UX-02, UX-03, UX-04 | Phase 5 |
| 10 | Quality Assurance & A/B Testing | QA-01, QA-02, QA-03, QA-04 | Phase 5, Phase 8 |

## Critical Path

```
Phase 1 (Infrastructure)
    ├── Phase 2 (Auth) ─────────────────┐
    │                                    │
    └── Phase 3 (만세력 Core) ──────────│
            │                            │
            Phase 4 (만세력 Advanced) ───│
                                         │
                            Phase 5 (AI + Basic Saju) ──┬── Phase 9 (Visual)
                                         │              │
                            Phase 6 (Payment) ──────────│── Phase 10 (QA/A/B)
                                         │              │
                            Phase 7 (Quotas) ───────────┤
                                                        │
                                            Phase 8 (Content Expansion)
```

**Critical path:** Phase 1 -> Phase 3 -> Phase 4 -> Phase 5 -> Phase 8
**Parallelizable:** Phase 2 || Phase 3 (after Phase 1); Phase 6 || Phase 5 (after Phase 2); Phase 9 || Phase 8 (after Phase 5)

---

## Phase 1: Project Infrastructure & Database

**Purpose:** Establish the monorepo structure, Rust workspace, TypeScript gateway scaffold, Flutter app scaffold, PostgreSQL schema, and CI pipeline. No user-facing features -- pure project foundation.

**Requirements:** None (infrastructure prerequisite)

**Plans:** (7/8 complete)
1. ~~Initialize monorepo with `apps/mobile/`, `services/gateway/`, `services/backend/` directory structure~~ DONE
2. ~~Set up Rust workspace with Cargo.toml and initial crates: `saju-common`, `saju-api`, `saju-engine`, `saju-user`, `saju-subscription`, `saju-ab`, `saju-image`~~ DONE
3. ~~Set up TypeScript gateway project with Hono, Zod, tsconfig, ESLint~~ DONE
4. ~~Set up Flutter project with Riverpod, go_router, Lottie dependency declarations, core theme/constants~~ DONE
5. Design and create PostgreSQL schema: users, saju_profiles, readings, subscriptions, usage_quotas, ab_experiments tables with migrations (SQLx)
6. ~~Configure Redis for session cache and rate limiting~~ DONE
7. ~~Set up Docker Compose for local development (Postgres, Redis, Rust backend, TS gateway)~~ DONE
8. ~~Establish CI pipeline (lint, typecheck, test for all three languages)~~ DONE

**Success Criteria:**
- `cargo build` compiles the Rust workspace without errors
- `npm run build` in gateway produces a working TypeScript build
- `flutter build` completes for both iOS and Android targets
- `docker-compose up` starts all services and they communicate (health check endpoints respond)
- Database migrations run successfully and schema matches design

---

## Phase 2: Authentication & User Management

**Purpose:** Users can sign up, log in with social providers, store their birth datetime profile, and maintain sessions across app restarts.

**Requirements:** AUTH-01, AUTH-02, AUTH-03, AUTH-04

**Plans:** (1/8 complete)
1. ~~Implement Rust user service: registration, profile CRUD, session token generation (saju-user crate)~~ DONE
2. Integrate Kakao OAuth2 login flow (gateway handles OAuth redirect, Rust stores user)
3. Integrate Naver OAuth2 login flow
4. Integrate Apple Sign-In flow
5. Implement JWT-based session management in TS gateway (issue, validate, refresh tokens)
6. Build Flutter auth screens: login (social provider buttons), birth datetime input (양력/음력 selector with 윤달 option), profile save
7. Implement Flutter secure token storage (flutter_secure_storage) and auto-login on app restart
8. Implement logout endpoint and Flutter logout flow (token invalidation)

**Success Criteria:**
- A user can sign up via Kakao, Naver, or Apple and lands on the home screen (AUTH-01)
- A user can enter and save their birth datetime with 양력/음력 toggle and the data persists in PostgreSQL (AUTH-02)
- Closing and reopening the app preserves the login session without re-authentication (AUTH-03)
- A user can log out and is returned to the login screen; subsequent API calls are rejected (AUTH-04)

---

## Phase 3: 만세력 Core Engine

**Purpose:** Implement the deterministic 만세력 (ten-thousand-year calendar) engine in Rust that correctly converts dates and computes the four pillars (사주팔자). This is the computational bedrock for every saju feature.

**Requirements:** MANSE-01, MANSE-02, MANSE-04, MANSE-05, MANSE-06

**Plans:**
1. Port/build 만세력 lookup tables in Rust (천간/지지 cycle data, validated against manseryeok-js and korean_lunar_calendar_py)
2. Implement 양력->음력, 음력->양력 conversion with 윤달 (leap month) handling (MANSE-02)
3. Implement 절기 (solar term) boundary calculation for month pillar determination -- month boundaries follow 절기, not calendar months (MANSE-05)
4. Implement 야자시 (23:00-01:00) day boundary logic -- births in this window must correctly assign the day pillar (MANSE-04)
5. Implement KST/JST historical timezone conversion for birth dates before 1961 (MANSE-06)
6. Implement four pillars (년주/월주/일주/시주) calculation from birth datetime, producing 천간/지지/오행 for each pillar (MANSE-01)
7. Build exhaustive test suite: 1,000+ test cases cross-referenced against 3+ independent 만세력 sources, covering edge cases (윤달, 절기 boundaries, 야자시, timezone transitions)

**Success Criteria:**
- Given any solar birth datetime (1900-2100), the engine outputs correct 천간/지지/오행 for all four pillars, validated against reference implementations (MANSE-01)
- Lunar-solar conversion is bidirectionally accurate including leap months, verified against Korean astronomical data (MANSE-02)
- Births at 23:30 are assigned to the correct day pillar per 야자시 convention (MANSE-04)
- A birth on a 절기 boundary day (e.g., 입춘) is assigned to the correct month pillar (MANSE-05)
- A birth in 1944 Seoul correctly applies JST offset; a birth in 1962 Seoul correctly applies KST (MANSE-06)

---

## Phase 4: 만세력 Advanced Cycles

**Purpose:** Extend the 만세력 engine with 대운/세운/월운/일운 cycle calculations. These cycles are required for fortune readings (daily, monthly) and life-flow analysis.

**Requirements:** MANSE-03

**Plans:**
1. Implement 대운 (major luck cycle, 10-year periods) calculation based on birth month pillar and gender
2. Implement 세운 (annual luck cycle) calculation based on the year's 천간/지지
3. Implement 월운 (monthly luck cycle) calculation based on the month's 천간/지지 within the current year
4. Implement 일운 (daily luck cycle) calculation based on the day's 천간/지지
5. Build comprehensive test suite for all cycle calculations, verifying against reference 만세력 sources for multiple birth dates across decades

**Success Criteria:**
- Given a user's four pillars, the engine correctly computes all 대운 periods with start ages, validated against reference sources (MANSE-03)
- 세운/월운/일운 for any given date are correctly computed relative to the user's birth data (MANSE-03)
- Edge cases (대운 transition years, 절기 boundary months in 월운) produce correct results

---

## Phase 5: AI Integration & Basic Saju Reading

**Purpose:** Connect the deterministic 만세력 engine to Claude AI for natural-language interpretation. Deliver the core user experience: a complete 사주팔자 reading with 성격, 적성, and 인생 흐름 analysis. The AI interprets pre-computed data only -- it never calculates saju.

**Requirements:** SAJU-01, SAJU-05, SAJU-06, SAJU-07

**Plans:**
1. Build Claude API client in Rust (thin HTTP wrapper over Messages API, with retry, timeout, error handling)
2. Design and implement prompt template system: composable prompt modules for 사주 context injection (pillars, 오행, 십신), separated by reading type
3. Implement 십신 (ten gods) relationship analysis from four pillars (determines personality/career interpretation framework)
4. Implement 오행 balance analysis (wood/fire/earth/metal/water distribution, 용신 identification)
5. Build "사주 profile" persistence: generate once per user, store structured saju data in PostgreSQL, reuse across all features for consistency
6. Implement 기본 사주 분석 prompt template: personality (성격), aptitude (적성), life flow (인생 흐름) -- AI receives only pre-computed data (SAJU-07)
7. Implement AI response validation: verify the AI output references the user's actual 천간/지지/오행 data, reject responses that contradict computed facts
8. Build Flutter 만세력 조회 screen: display 천간/지지/십성/지장간 in traditional format (SAJU-05)
9. Build Flutter 사주 분석 result screen: display AI interpretation with structured saju data summary
10. Wire end-to-end flow: Flutter input -> TS Gateway (auth) -> Rust Engine (compute + prompt + AI) -> Flutter display

**Success Criteria:**
- A user enters their birth datetime and receives a complete 사주팔자 analysis covering 성격, 적성, 인생 흐름 (SAJU-01)
- A user can view their 만세력 data: 천간/지지/십성/지장간 in a structured visual format (SAJU-05)
- A user can view their 성격/적성 analysis derived from their saju (SAJU-06)
- The AI interpretation text references the user's specific saju structure (일간, 오행, 십신) -- no generic horoscope content (SAJU-07)
- AI never fabricates saju calculations: all 천간/지지/오행 values in the response match the engine's computed output (SAJU-07)

---

## Phase 6: Subscription & Payment Infrastructure

**Purpose:** Implement the 4-tier revenue model and in-app purchase system. Users can subscribe (일반/프리미엄) or make per-reading purchases. Apple App Store and Google Play receipts are verified server-side.

**Requirements:** PAY-01, PAY-02, PAY-03, PAY-04, PAY-07, PAY-08

**Plans:**
1. Implement subscription service in Rust (saju-subscription crate): tier management (free, per-reading, standard, premium), subscription lifecycle (create, renew, cancel, expire)
2. Implement Apple App Store receipt verification in TS gateway (App Store Server API v2)
3. Implement Google Play Billing receipt verification in TS gateway (Google Play Developer API)
4. Set up App Store Server Notifications v2 and Google RTDN (Pub/Sub) for subscription lifecycle events (renewal, cancellation, billing issues)
5. Implement 건별 (per-reading) purchase flow: user pays 1,000-2,000원 per reading, receipt verified, reading unlocked
6. Build Flutter subscription UI: tier comparison screen, subscription purchase flow via RevenueCat
7. Build Flutter 건별 purchase flow: purchase button on locked content, payment completion, content unlock
8. Implement free tier content delivery: 1-3 line summary fortune visible without payment (PAY-01)
9. Add "entertainment purposes" disclaimer and ensure meaningful free-tier content for App Store compliance

**Success Criteria:**
- A non-paying user sees a 1-3 line fortune summary for free (PAY-01)
- A user can pay 1,000-2,000원 per reading and immediately access the full analysis (PAY-02)
- A user can subscribe to 일반 구독 (월 15,000원) via iOS or Android and their tier is reflected in the app (PAY-03)
- A user can subscribe to 프리미엄 구독 (월 30,000원) and their tier is reflected in the app (PAY-04)
- iOS App Store in-app purchase completes successfully with server-side receipt verification (PAY-07)
- Google Play in-app purchase completes successfully with server-side receipt verification (PAY-08)

---

## Phase 7: Usage Quotas & Entitlement Enforcement

**Purpose:** Enforce subscription-tier-based usage limits across all features. Quotas are checked server-side (never client-only) to prevent bypass.

**Requirements:** PAY-05, PAY-06, PAY-09

**Plans:**
1. Implement Redis-based usage counter system: atomic increment per user per feature per period (daily/monthly)
2. Implement quota enforcement middleware in TS gateway: check user's tier and remaining quota before forwarding to Rust backend
3. Define quota rules per tier per feature: standard subscriber gets 오늘운세 5-8줄 daily, 이번달 20-30줄 monthly, 궁합 10-30줄 3x/month, 질문 5-8줄 10x/month
4. Define premium quota rules: 2-3x of standard limits across all features
5. Implement quota reset logic: daily counters reset at midnight KST, monthly counters reset on 1st of month
6. Build Flutter quota display: show remaining uses per feature, prompt upgrade when quota exhausted
7. Implement Redis-PostgreSQL sync for quota persistence (handle Redis restart without losing counts)

**Success Criteria:**
- A 일반 구독자 receives the documented usage limits: 오늘운세 5-8줄/day, 이번달 20-30줄/month, 궁합 10-30줄 3x/month, 질문 5-8줄 10x/month (PAY-05)
- A 프리미엄 구독자 receives 2-3x the standard limits (PAY-06)
- When a user exhausts their quota, the request is rejected server-side with a clear "quota exceeded" response, and the Flutter app shows an upgrade prompt (PAY-09)
- A free user who attempts to access paid content is blocked server-side, not just client-side (PAY-09)

---

## Phase 8: Content Expansion

**Purpose:** Expand from basic saju reading to all content types: 궁합, 오늘의 운세, 이번달 운세, and 질문형 상담. Each gets its own prompt template family, respecting the anti-pattern of monolithic prompts.

**Requirements:** SAJU-02, SAJU-03, SAJU-04, QNST-01, QNST-02, QNST-03

**Plans:**
1. Implement 궁합 analysis: compute two users' four pillars, compare 오행/십신 relationships, build 궁합-specific prompt template (SAJU-02)
2. Build Flutter 궁합 input screen (two birth datetimes) and result screen (compatibility analysis with categories: 연애/결혼)
3. Implement 오늘의 운세: daily fortune generation using 일운 + user's saju profile, with caching in Redis for same-day requests (SAJU-03)
4. Build Flutter 오늘의 운세 screen with daily refresh
5. Implement 이번달 운세: monthly fortune generation using 월운 + user's saju profile, generated once per month (SAJU-04)
6. Build Flutter 이번달 운세 screen
7. Implement 질문형 상담: free-text user question input, saju-context-enriched prompt to Claude, response with user's saju data as context (QNST-01, QNST-02)
8. Build Flutter 질문형 상담 chat-style screen with question input and AI response display
9. Enforce per-feature quota limits on 질문형 상담 (monthly question count per tier) (QNST-03)
10. Integrate all content types with quota enforcement middleware

**Success Criteria:**
- A user can enter two birth datetimes and receive a 궁합 analysis for 연애/결혼 compatibility (SAJU-02)
- A user sees a fresh 오늘의 운세 each day that references their specific saju data (SAJU-03)
- A user sees a fresh 이번달 운세 each month that references their specific saju data (SAJU-04)
- A user can type a free-text question and receive an AI answer grounded in their saju profile (QNST-01, QNST-02)
- 질문형 상담 respects monthly question limits per subscription tier -- exceeding the limit blocks further questions (QNST-03)

---

## Phase 9: Visual Experience

**Purpose:** Integrate 웹툰-style imagery and Lottie animations across the app to deliver the immersive visual UX that differentiates 사주천명 from text-heavy competitors.

**Requirements:** UX-01, UX-02, UX-03, UX-04

**Plans:**
1. Define visual style guide: character design direction, color palette, illustration style rules for consistency across all generated images (UX-04)
2. Implement nano banana API client in Rust (saju-image crate): image generation requests, async retrieval, S3/GCS storage
3. Build image caching pipeline: CDN setup, cache by saju archetype to reduce generation volume
4. Generate 웹툰-style character illustrations for saju analysis results (UX-01, UX-02)
5. Design and implement onboarding flow with visual storytelling (웹툰 panels introducing the app)
6. Integrate Lottie animations: onboarding transitions, result screen loading/reveal, screen transitions, element highlights (UX-03)
7. Apply 웹툰 imagery to 궁합, 운세, and 질문상담 result screens (UX-01)
8. Quality review: audit all screens for visual consistency, ensure generated images match the style guide (UX-04)

**Success Criteria:**
- Saju analysis results are presented in 웹툰 panel format with characters illustrating the interpretation (UX-01)
- Images are generated via nano banana AI and display consistently across different readings (UX-02)
- Lottie animations play during onboarding, result reveal, and screen transitions (UX-03)
- All generated images and animations follow a consistent visual style across the entire app (UX-04)

---

## Phase 10: Quality Assurance & A/B Testing

**Purpose:** Build the expert-review A/B testing pipeline that systematically improves saju interpretation accuracy over time. This is the core differentiator -- no competitor has a systematic expert-validated prompt optimization system.

**Requirements:** QA-01, QA-02, QA-03, QA-04

**Plans:**
1. Build A/B experiment management in Rust (saju-ab crate): create experiments, define prompt variants, assign variant IDs
2. Implement sticky variant assignment in TS gateway: user_id hash determines variant, ensuring consistent experience per user
3. Build expert review admin interface: display saju readings with computed data and AI interpretation, allow 역학가 to score on 사주이론 부합도, 해석 자연스러움, 실용성 (1-5 scale) (QA-01)
4. Implement A/B comparison view: show same saju input with two different prompt variant outputs side-by-side for expert evaluation (QA-02)
5. Build statistical analysis pipeline: Bayesian A/B testing to determine winning variant with confidence intervals
6. Implement prompt version management: promote winning variant to default, archive losing variants, track version history (QA-03)
7. Implement consistency validation: for the same user, verify that readings across features (기본분석, 궁합, 운세) do not contradict each other (QA-04)
8. Build consistency check automation: flag readings where AI output contradicts the user's established saju profile

**Success Criteria:**
- An expert (역학가) can log into the admin system, view AI-generated readings, and score them on accuracy dimensions (QA-01)
- The system can present the same saju input processed by two different prompt variants for side-by-side comparison (QA-02)
- When a variant wins statistically, it can be promoted to the default prompt, and subsequent readings use the winning version (QA-03)
- A user who receives readings across multiple features (기본분석, 오늘운세, 궁합) never sees contradictory statements about their core saju characteristics (QA-04)

---

## Requirement Coverage Verification

**Total v1 requirements:** 37
**Mapped to phases:** 37
**Unmapped:** 0

| Category | Count | Phases |
|----------|-------|--------|
| MANSE (만세력) | 6 | Phase 3 (5), Phase 4 (1) |
| AUTH (인증) | 4 | Phase 2 (4) |
| SAJU (사주 분석) | 7 | Phase 5 (4), Phase 8 (3) |
| QNST (질문 상담) | 3 | Phase 8 (3) |
| PAY (수익화) | 9 | Phase 6 (6), Phase 7 (3) |
| UX (비주얼) | 4 | Phase 9 (4) |
| QA (품질 보증) | 4 | Phase 10 (4) |

**100% coverage confirmed.** Every v1 requirement maps to exactly one phase.

---

## Phase Ordering Rationale

1. **Phase 1 (Infrastructure)** comes first because every other phase depends on the project scaffold, database, and CI.
2. **Phase 2 (Auth) and Phase 3 (만세력 Core)** can proceed in parallel after Phase 1. Auth is needed for user profiles; 만세력 is needed for all saju computation.
3. **Phase 4 (만세력 Advanced)** extends Phase 3 with cycle calculations needed for daily/monthly fortunes.
4. **Phase 5 (AI + Basic Saju)** requires Phase 2 (user profiles) and Phase 4 (full engine) to deliver end-to-end readings.
5. **Phase 6 (Payment)** requires Phase 2 (user accounts) and should be ready before content expansion.
6. **Phase 7 (Quotas)** builds on Phase 6's subscription tiers to enforce usage limits.
7. **Phase 8 (Content)** requires Phase 5 (engine + AI) and Phase 7 (quota enforcement) to deliver all content types with proper limits.
8. **Phase 9 (Visual)** requires Phase 5 (content to illustrate) and can proceed in parallel with Phases 6-8.
9. **Phase 10 (QA/A/B)** requires Phase 5 (readings to test) and Phase 8 (all content types) for meaningful expert review.

**Risk mitigation alignment:**
- Top pitfall (AI hallucination) addressed in Phase 5 via deterministic compute + AI validation
- Second pitfall (만세력 errors) addressed in Phase 3 with exhaustive test suites
- Third pitfall (IAP compliance) addressed in Phase 6 with disclaimer and generous free tier

---
*Roadmap created: 2026-03-26*
*Last updated: 2026-03-26*
