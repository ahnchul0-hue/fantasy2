# Project Research Summary

**Project:** AI 사주 앱 (사주천명)
**Domain:** AI-powered Korean fortune-telling (사주) mobile application
**Researched:** 2026-03-26
**Confidence:** HIGH

## Executive Summary

사주천명 is an AI-powered Korean fortune-telling mobile app that combines a deterministic 만세력 (ten-thousand-year calendar) engine with Claude AI interpretation, delivered through a visually immersive 웹툰 + Lottie animation UX. Research across stack, features, architecture, and pitfalls confirms this is a technically feasible but domain-complex product. The recommended approach is a three-tier architecture (Flutter mobile app, TypeScript API gateway, Rust backend) where the critical insight is strict separation of deterministic 사주 calculation from AI interpretation -- the LLM must never compute 사주 data, only interpret pre-computed results.

The competitive landscape (청월당, 점신, 포스텔러, 헬로우봇) reveals that interpretation accuracy is the #1 user pain point. The proposed expert-review A/B testing system is a genuine differentiator that no competitor has implemented systematically. The 웹툰-style storytelling UX borrowed from 청월당's success, combined with Lottie animations, provides the second axis of differentiation.

The primary risks are: (1) AI hallucination producing theoretically incorrect 사주 interpretations, mitigated by the deterministic engine + validation layer; (2) incorrect 만세력 implementation destroying all downstream accuracy, mitigated by exhaustive test suites against verified sources; and (3) Apple/Google IAP compliance for fortune-telling apps, which require "entertainment purposes" disclaimers and generous free-tier content. Subscription pricing (월 15,000/30,000원) needs market validation -- Korean 사주 users are accustomed to per-reading pricing, and the subscription model may need adjustment post-launch.

## Key Findings

### Recommended Stack

The stack follows a three-language architecture: Rust for the compute-heavy 사주 engine and core backend services, TypeScript (Hono) for a thin API gateway handling auth/rate-limiting/IAP verification, and Flutter/Dart for cross-platform mobile. PostgreSQL with JSONB stores flexible 사주 data structures, Redis handles caching and rate limiting. See [STACK.md](./STACK.md) for full details.

**Core technologies:**
- **Rust (axum + tokio + sqlx):** Backend core -- 만세력 engine, user/subscription/A/B services. Memory safety and type system ensure correctness for critical 사주 calculations
- **TypeScript (Hono + Zod):** API gateway -- auth, rate limiting, IAP receipt verification, A/B routing. Fast iteration for cross-cutting concerns
- **Flutter (Riverpod + go_router + Lottie):** Cross-platform mobile app with animation-driven UX and RevenueCat for IAP management
- **PostgreSQL 16+:** Primary data store with JSONB for flexible 사주 result schemas, pgcrypto for PII encryption
- **Claude Messages API:** AI interpretation of pre-computed 사주 data via direct HTTP (no SDK -- build thin Rust wrapper)
- **Nano Banana API (Gemini image generation):** 웹툰-style character illustrations and onboarding imagery

### Expected Features

See [FEATURES.md](./FEATURES.md) for full analysis including competitor comparison.

**Must have (table stakes):**
- 만세력 엔진 (천간/지지/오행/십성 계산) -- foundation for all features
- 사주팔자 기본 분석 (성격, 적성, 인생 흐름) -- the app's core value
- 궁합 (연애/결혼 궁합) -- highest usage motivation and viral potential
- 오늘의 운세 + 이번달 운세 -- DAU/retention drivers via push notifications
- 사용자 인증 (카카오/애플/구글 소셜 로그인) -- prerequisite for payments
- 인앱 결제 + 4단계 수익 모델 + 사용량 제한 -- monetization infrastructure
- 웹툰식 이미지 (core screens) + Lottie 애니메이션 (minimum scope) -- primary UX differentiator

**Should have (competitive differentiators, post-launch):**
- AI 질문형 상담 (자유 질문) -- high value but LLM cost implications
- 전문가 검수 A/B 테스트 -- systematic accuracy improvement, unique differentiator
- 대운/세운 흐름 시각화 (인생 타임라인) -- depth for power users
- 신년운세 상세 보고서 -- seasonal marketing opportunity

**Defer (v2+):**
- 다국어 지원 (영어/일본어/중국어)
- 타로/별자리 등 추가 점술
- AI 맞춤형 실행 가이드

### Architecture Approach

The architecture follows a domain-driven design where the 사주 engine performs deterministic calculations in Rust, then feeds structured results to Claude AI for natural-language interpretation. The TypeScript gateway handles cross-cutting concerns (auth, rate limiting, IAP, A/B routing) so the Rust backend stays pure domain logic. A "사주 profile" persistence layer ensures consistency across all features for the same user. See [ARCHITECTURE.md](./ARCHITECTURE.md) for full diagrams and data flows.

**Major components:**
1. **Flutter Mobile App** -- UI rendering, Lottie animations, 웹툰 imagery display, Riverpod state management, RevenueCat IAP
2. **TypeScript API Gateway (Hono)** -- JWT auth, Redis rate limiting, A/B variant assignment, Apple/Google receipt forwarding
3. **Rust Saju Engine** -- 만세력 calculation, 사주팔자 computation, 오행/십신 analysis, Claude prompt construction
4. **Rust User/Subscription/A/B Services** -- Profile management, tier enforcement, usage quotas, expert review pipeline
5. **Data Layer** -- PostgreSQL (primary), Redis (cache/rate limits), S3/GCS (generated images), CDN

### Critical Pitfalls

See [PITFALLS.md](./PITFALLS.md) for all 10 pitfalls with recovery strategies.

1. **AI hallucination in 사주 interpretations** -- Never let the LLM calculate 천간/지지/오행; compute deterministically in Rust and pass as structured input. Validate AI output against computed data before serving
2. **Incorrect 만세력 implementation** -- Use verified lookup tables, handle 절기 boundaries and timezone transitions (KST/JST), build 1,000+ test cases against 3+ independent reference sources
3. **Apple/Google IAP compliance rejection** -- Include "entertainment purposes" disclaimers, ensure meaningful free-tier content, follow subscription transparency requirements; budget 2-4 weeks for review
4. **Generic horoscope content (Barnum effect)** -- Every interpretation must reference the user's specific 사주 structure (일간, 용신, 대운/세운); parameterize prompts with computed data
5. **Contradictory readings across features** -- Persist a stable "사주 profile" generated once; all features reference this profile. Use low LLM temperature (0.1-0.3) and consistency validation

## Implications for Roadmap

Based on research, suggested phase structure:

### Phase 1: Foundation
**Rationale:** Everything depends on the 만세력 engine being correct and the user/auth system being in place. Architecture decisions (Rust/TS boundary, 사주 profile persistence, prompt structure) must be made here to avoid costly rewrites.
**Delivers:** PostgreSQL schema + migrations, Rust workspace scaffold, user service (auth with 카카오/애플/구글), TS gateway scaffold, Flutter app scaffold with navigation and auth screens
**Addresses:** User authentication (FEATURES), project infrastructure
**Avoids:** Rust backend complexity (Pitfall 9) by defining clear Rust/TS boundaries upfront; contradictory readings (Pitfall 7) by designing 사주 profile persistence from the start

### Phase 2: Core Saju Engine
**Rationale:** The 만세력 engine is the computational bedrock for every feature. Must be exhaustively tested before any AI interpretation or content features.
**Delivers:** 만세력 data tables + lookup, 사주팔자 (four pillars) calculation, 오행/십신/신살 analysis, Claude AI client + prompt templates, gateway routing to Rust, Flutter 사주 input + result display
**Uses:** Rust (chrono/chrono-tz, serde), Claude Messages API (reqwest), Flutter (Riverpod, go_router)
**Implements:** Domain-Driven Saju Engine pattern (Architecture Pattern 1)
**Avoids:** AI hallucination (Pitfall 1), incorrect 만세력 (Pitfall 2), generic content (Pitfall 4), missing edge cases (Pitfall 10)

### Phase 3: Monetization
**Rationale:** Revenue infrastructure must be in place before expanding content. Building payment without a working product to sell wastes effort, so this follows Phase 2.
**Delivers:** Subscription service (tier management, quota tracking), IAP receipt verification (Apple + Google), quota enforcement middleware, Flutter subscription UI + IAP flow, 건별 purchase flow
**Uses:** RevenueCat (purchases_flutter), TS gateway IAP middleware, Rust subscription service
**Implements:** Tiered Usage Quota Enforcement pattern (Architecture Pattern 4)
**Avoids:** IAP compliance violations (Pitfall 3), subscription pricing misalignment (Pitfall 5) by building flexible server-configured pricing

### Phase 4: Content Expansion
**Rationale:** With the engine and monetization working, expand to all content types. These features share the same 만세력 engine and benefit from quota enforcement.
**Delivers:** 궁합 (compatibility) analysis + screens, 오늘의 운세 (daily fortune cron + cache + push), 이번달 운세, 질문형 상담 (AI Q&A with usage limits)
**Uses:** Redis (daily fortune cache), Firebase Messaging (push notifications), Claude API (per-feature prompt templates)
**Implements:** Separate prompt template families per reading type (avoiding Architecture Anti-Pattern 3)

### Phase 5: Visual Experience
**Rationale:** Visual differentiation can be developed in parallel after Phase 2 but is listed sequentially because it enhances existing content. Image generation pipeline needs content to illustrate.
**Delivers:** Nano banana integration for 웹툰 imagery, Lottie animation integration, image caching + CDN, onboarding flow with visual storytelling
**Uses:** Nano Banana API (reqwest), Lottie (Flutter), S3/GCS + CloudFront/CDN
**Avoids:** Image style inconsistency (Pitfall 6) by defining visual style guide before asset production

### Phase 6: Accuracy Optimization
**Rationale:** Requires sufficient reading volume for statistical significance. Expert review is most valuable once all reading types exist.
**Delivers:** A/B testing framework, expert review panel tooling, variant assignment in gateway, statistical analysis pipeline, prompt version management
**Implements:** Expert-Review A/B Testing Pipeline (Architecture Pattern 3)

### Phase Ordering Rationale

- **Phase 1 -> 2 -> 3 is the critical path.** Every content feature depends on the 만세력 engine (Phase 2), and monetization (Phase 3) must be ready before content expansion makes financial sense.
- **Phase 4 and 5 can be parallelized** after Phase 2 is complete. Visual experience development doesn't depend on content expansion and vice versa.
- **Phase 6 comes last** because A/B testing needs reading volume to be statistically meaningful, and all reading types should exist to optimize.
- **Pitfall avoidance drives early phases:** The top 3 pitfalls (AI hallucination, 만세력 errors, IAP compliance) all map to Phases 1-3, confirming this order addresses the highest risks first.

### Research Flags

Phases likely needing deeper research during planning:
- **Phase 2 (Saju Engine):** 만세력 data sourcing and 절기 boundary logic require cross-referencing with Korean astronomical data. 야자시 convention decision needs domain expert input. Prompt engineering for 사주 interpretation needs iteration with a practicing 역학가.
- **Phase 3 (Monetization):** Apple/Google IAP guidelines for fortune-telling apps are strict and evolving. Pricing model needs user research/survey validation before committing.
- **Phase 5 (Visual Experience):** Nano banana API capabilities for consistent 웹툰 style need prototyping. May need human artist for base character designs.

Phases with standard patterns (lower research risk):
- **Phase 1 (Foundation):** Well-documented patterns for Rust/axum setup, Flutter scaffold, PostgreSQL schema design, social login integration.
- **Phase 4 (Content Expansion):** Standard CRUD + caching patterns. Push notification integration is well-documented.
- **Phase 6 (A/B Testing):** Bayesian A/B testing methodology is well-established. Implementation is straightforward once the data pipeline exists.

## Confidence Assessment

| Area | Confidence | Notes |
|------|------------|-------|
| Stack | HIGH | All recommended technologies are mature, well-documented, and have strong ecosystem support in 2026. Verified via official docs and community sources |
| Features | HIGH | Competitive analysis covers 6+ Korean 사주 apps with user reviews and market data. MVP scope aligns with PROJECT.md requirements |
| Architecture | HIGH | Three-tier pattern (mobile + gateway + backend) is proven. Domain-driven 사주 engine pattern is the correct approach based on 사주 domain requirements |
| Pitfalls | HIGH | 10 pitfalls identified from competitive analysis, app store policies, 사주 domain knowledge, and common AI app failure modes. Recovery strategies provided |

**Overall confidence:** HIGH

### Gaps to Address

- **만세력 data source selection:** Need to identify and license specific 만세력 lookup table data (reference implementations exist in manseryeok-js and korean_lunar_calendar_py, but porting and verification needed)
- **역학가 (fortune-teller) consultant:** Prompt engineering quality and content policy depend on domain expert input. Need to engage one before Phase 2 prompt work begins
- **Subscription pricing validation:** 월 15,000/30,000원 tiers are hypothetical. Need user research or beta pricing test before Phase 3 commitment. Build payment system flexible enough to adjust tiers server-side
- **Nano banana style consistency:** Untested whether the API can maintain consistent 웹툰 style across sessions. Prototype needed before Phase 5 commitment; fallback is commissioning a human 웹툰 artist for base assets
- **야자시 (late night hour) convention:** The 사주 community is split on how to handle births between 23:00-01:00. This is a product decision, not a technical one, and must be made explicitly before Phase 2 implementation

## Sources

### Primary (HIGH confidence)
- [Axum 0.8.0 Announcement](https://tokio.rs/blog/2025-01-01-announcing-axum-0-8-0) -- Rust web framework selection
- [Hono vs Fastify](https://betterstack.com/community/guides/scaling-nodejs/hono-vs-fastify/) -- TS gateway framework
- [Best Flutter State Management 2026](https://foresightmobile.com/blog/best-flutter-state-management) -- Riverpod recommendation
- [RevenueCat Flutter IAP](https://medium.com/blocship/in-app-purchases-with-revenue-cat-flutter-2025-36adbef2c2d5) -- IAP integration
- [manseryeok-js](https://github.com/urstory/manseryeok-js) -- Reference 만세력 implementation for porting
- [korean_lunar_calendar_py](https://github.com/usingsky/korean_lunar_calendar_py) -- Reference lunar calendar conversion
- Apple Guidelines 1.4.2, 3.1.1, 5.6 -- App Store compliance for fortune-telling apps
- Korean 개인정보보호법 (PIPA) -- Birth date and personal data handling requirements

### Secondary (MEDIUM confidence)
- [청월당 사주, GPT 스토어 세계 1위](https://www.mt.co.kr/industry/2025/11/06/2025110614011376959) -- Competitive benchmark
- [인기 사주앱 비교분석 (마이파이, 포스텔러, 점신)](https://brunch.co.kr/@4e2b4f97d7214af/39) -- Feature landscape
- [점집 대신 AI 찾는 MZ세대](https://www.kmjournal.net/news/articleView.html?idxno=8593) -- Target market insights
- [RevenueCat hybrid monetization 2026](https://www.revenuecat.com/blog/growth/ai-hybrid-monetization/) -- Pricing model trends
- [Nano Banana Pro API Guide](https://www.atlascloud.ai/blog/guides/how-to-use-nano-banana-pro-api-the-complete-guide-in-2026) -- Image generation

### Tertiary (LOW confidence)
- Subscription pricing assumptions (월 15,000/30,000원) -- needs user validation
- Nano banana style consistency claims -- needs prototype verification
- 야자시 convention prevalence among modern Korean 사주 practitioners -- needs domain expert input

---
*Research completed: 2026-03-26*
*Ready for roadmap: yes*
