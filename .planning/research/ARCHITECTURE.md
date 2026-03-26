# Architecture Research

**Domain:** AI-powered Korean fortune-telling (사주) mobile application
**Researched:** 2026-03-26
**Confidence:** HIGH

## Standard Architecture

### System Overview

```
┌─────────────────────────────────────────────────────────────────────────┐
│                         CLIENT LAYER                                    │
│  ┌───────────────────────────────────────────────────────────────────┐  │
│  │                    Flutter Mobile App                             │  │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐            │  │
│  │  │ 사주분석  │ │   궁합   │ │ 운세     │ │ 질문상담  │            │  │
│  │  │ (Reading) │ │(Compat.) │ │(Fortune) │ │(Consult) │            │  │
│  │  └────┬─────┘ └────┬─────┘ └────┬─────┘ └────┬─────┘            │  │
│  │       │            │            │            │                    │  │
│  │  ┌────┴────────────┴────────────┴────────────┴─────┐             │  │
│  │  │           State Management (Riverpod)           │             │  │
│  │  └────────────────────┬────────────────────────────┘             │  │
│  │                       │                                          │  │
│  │  ┌────────────────────┴────────────────────────────┐             │  │
│  │  │              API Client / Auth Layer             │             │  │
│  │  └────────────────────┬────────────────────────────┘             │  │
│  └───────────────────────┼──────────────────────────────────────────┘  │
└──────────────────────────┼──────────────────────────────────────────────┘
                           │ HTTPS (REST/JSON)
┌──────────────────────────┼──────────────────────────────────────────────┐
│                      API GATEWAY LAYER                                  │
│  ┌───────────────────────┴────────────────────────────────────────────┐ │
│  │              TypeScript API Gateway (Node.js)                      │ │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐             │ │
│  │  │   Auth   │ │   Rate   │ │  A/B     │ │  IAP     │             │ │
│  │  │Middleware │ │ Limiter  │ │ Router   │ │ Verify   │             │ │
│  │  └──────────┘ └──────────┘ └──────────┘ └──────────┘             │ │
│  └───────────────────────┬────────────────────────────────────────────┘ │
└──────────────────────────┼──────────────────────────────────────────────┘
                           │ gRPC / Internal HTTP
┌──────────────────────────┼──────────────────────────────────────────────┐
│                      CORE SERVICE LAYER                                 │
│  ┌───────────────────────┴────────────────────────────────────────────┐ │
│  │                   Rust Backend Services                            │ │
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐             │ │
│  │  │  Saju    │ │  User    │ │Subscrip- │ │  A/B     │             │ │
│  │  │  Engine  │ │ Service  │ │tion Svc  │ │ Test Svc │             │ │
│  │  └────┬─────┘ └────┬─────┘ └────┬─────┘ └────┬─────┘             │ │
│  │       │            │            │            │                    │ │
│  │  ┌────┴────┐  ┌────┴────┐                                        │ │
│  │  │ Claude  │  │  Image  │                                        │ │
│  │  │   AI    │  │  Gen    │                                        │ │
│  │  │ Client  │  │(nanobnn)│                                        │ │
│  │  └─────────┘  └─────────┘                                        │ │
│  └────────────────────────────────────────────────────────────────────┘ │
└──────────────────────────┼──────────────────────────────────────────────┘
                           │
┌──────────────────────────┼──────────────────────────────────────────────┐
│                       DATA LAYER                                        │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐               │
│  │PostgreSQL│  │  Redis   │  │   S3/    │  │  Event   │               │
│  │ (Primary)│  │ (Cache)  │  │  Object  │  │   Log    │               │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘               │
└─────────────────────────────────────────────────────────────────────────┘
```

### Component Responsibilities

| Component | Responsibility | Typical Implementation |
|-----------|----------------|------------------------|
| **Flutter App** | UI rendering, user input, local state, Lottie animations, webcomic-style imagery display | Flutter + Riverpod + Lottie + cached_network_image |
| **TS API Gateway** | Request routing, auth verification, rate limiting, IAP receipt validation, A/B test variant assignment | Node.js + Express/Fastify + JWT + Redis |
| **Rust Saju Engine** | 사주 calculation (만세력/천간지지), prompt construction, Claude AI orchestration, result formatting | Rust + Actix-Web/Axum + serde + Claude API client |
| **Rust User Service** | User registration, profile (생년월일시) storage, session management | Rust + SQLx + argon2 |
| **Rust Subscription Service** | Subscription tier management, usage quota tracking, entitlement enforcement | Rust + SQLx + App Store/Play Store server APIs |
| **Rust A/B Test Service** | Experiment management, variant assignment, expert review data collection, accuracy metrics | Rust + SQLx + statistical analysis |
| **Claude AI Client** | Prompt engineering for 사주 interpretation, response parsing, hallucination guard prompts | Rust HTTP client + Claude Messages API |
| **Image Gen (nano banana)** | Webcomic-style imagery, Lottie-compatible assets, onboarding illustrations | API client to nano banana service |
| **PostgreSQL** | User profiles, 사주 readings, subscription records, A/B test results, expert reviews | PostgreSQL 16+ with JSONB for flexible 사주 data |
| **Redis** | Session cache, rate limit counters, daily fortune cache, A/B variant cache | Redis 7+ |

## Recommended Project Structure

```
saju/
├── apps/
│   └── mobile/                    # Flutter mobile app
│       ├── lib/
│       │   ├── core/              # App-wide config, theme, constants
│       │   ├── features/          # Feature-based modules
│       │   │   ├── saju/          # 사주팔자 analysis screens
│       │   │   ├── compatibility/ # 궁합 screens
│       │   │   ├── daily_fortune/ # 오늘의 운세
│       │   │   ├── monthly/       # 이번달 운세
│       │   │   ├── consultation/  # 질문형 상담
│       │   │   ├── onboarding/    # Onboarding flow
│       │   │   ├── auth/          # Login/signup
│       │   │   └── subscription/  # IAP + subscription management
│       │   ├── shared/            # Shared widgets, Lottie wrappers
│       │   └── data/              # API client, models, repositories
│       ├── assets/
│       │   ├── lottie/            # Lottie animation JSON files
│       │   └── images/            # Static webcomic assets
│       └── pubspec.yaml
│
├── services/
│   ├── gateway/                   # TypeScript API Gateway
│   │   ├── src/
│   │   │   ├── middleware/        # Auth, rate-limit, A/B routing
│   │   │   ├── routes/            # Route definitions
│   │   │   ├── validators/        # Request validation schemas
│   │   │   └── services/          # IAP verification, proxy logic
│   │   ├── package.json
│   │   └── tsconfig.json
│   │
│   └── backend/                   # Rust Backend
│       ├── crates/
│       │   ├── saju-engine/       # 사주 calculation + AI orchestration
│       │   │   ├── src/
│       │   │   │   ├── calendar/  # 만세력 (10,000-year calendar) logic
│       │   │   │   ├── pillars/   # 사주팔자 (four pillars) computation
│       │   │   │   ├── analysis/  # 오행/십신/12운성 analysis
│       │   │   │   ├── prompts/   # Claude prompt templates
│       │   │   │   └── ai/        # Claude API client + response parsing
│       │   │   └── Cargo.toml
│       │   ├── saju-api/          # HTTP handlers + routing
│       │   ├── saju-user/         # User management
│       │   ├── saju-subscription/ # Subscription + quota management
│       │   ├── saju-ab/           # A/B testing framework
│       │   ├── saju-image/        # nano banana image generation client
│       │   └── saju-common/       # Shared types, errors, config
│       ├── migrations/            # SQLx database migrations
│       └── Cargo.toml             # Workspace manifest
│
├── infra/                         # Infrastructure configuration
│   ├── docker/                    # Dockerfiles per service
│   ├── k8s/                       # Kubernetes manifests (future)
│   └── terraform/                 # Cloud infrastructure (future)
│
├── docs/                          # Documentation
│   ├── api/                       # API specifications (OpenAPI)
│   └── saju/                      # 사주 domain knowledge docs
│
└── .planning/                     # Project planning (this directory)
```

### Structure Rationale

- **`apps/mobile/`:** Single Flutter app with feature-based module organization. Each feature folder contains its screens, widgets, and local state, keeping domain concerns isolated. Shared UI elements (Lottie wrappers, common widgets) stay in `shared/`.
- **`services/gateway/`:** Thin TypeScript layer that handles cross-cutting concerns (auth, rate limiting, IAP verification) before requests reach the Rust backend. Keeps the Rust backend focused on domain logic.
- **`services/backend/crates/`:** Rust workspace with domain-driven crate boundaries. The `saju-engine` crate is the heart of the system, containing 사주 calculation logic, prompt engineering, and AI client. Separate crates for user, subscription, and A/B testing allow independent development and testing.
- **`infra/`:** Infrastructure as code, separate from application logic.

## Architectural Patterns

### Pattern 1: Domain-Driven Saju Engine with AI Augmentation

**What:** The 사주 engine performs deterministic calculations (천간지지, 오행 분석) in Rust, then constructs structured prompts for Claude AI to generate natural-language interpretations. The AI never "calculates" 사주 -- it only interprets pre-computed results.

**When to use:** Always for 사주 readings. This is the core architectural decision that prevents AI hallucination on factual 사주 data.

**Trade-offs:**
- Pro: Deterministic accuracy for 사주 calculations; AI focused on its strength (natural language)
- Pro: Testable separately -- 사주 math can be unit-tested without AI
- Con: Requires deep 사주 domain modeling in Rust
- Con: Prompt engineering complexity to ensure interpretations align with 사주 theory

**Example (Rust pseudocode):**
```rust
// Step 1: Deterministic calculation (no AI)
let pillars = SajuEngine::calculate_four_pillars(birth_datetime);
let five_elements = analyze_five_elements(&pillars);
let ten_gods = analyze_ten_gods(&pillars);

// Step 2: Structured prompt with computed facts
let prompt = PromptBuilder::new()
    .with_system("You are a 사주 interpretation expert...")
    .with_pillars(&pillars)         // 년주, 월주, 일주, 시주
    .with_elements(&five_elements)  // 오행 분석 결과
    .with_ten_gods(&ten_gods)       // 십신 관계
    .with_user_question(&question)
    .build();

// Step 3: AI interprets the pre-computed data
let interpretation = claude_client.send(prompt).await?;
```

### Pattern 2: Gateway as Cross-Cutting Concern Layer

**What:** The TypeScript API Gateway handles all cross-cutting concerns (authentication, rate limiting, A/B variant assignment, IAP receipt verification) so the Rust backend remains pure domain logic. The gateway does NOT contain business logic.

**When to use:** For all client-to-backend communication. The Flutter app never calls the Rust backend directly.

**Trade-offs:**
- Pro: Clean separation -- Rust backend has no auth/billing concerns
- Pro: TypeScript ecosystem is stronger for IAP receipt validation libraries and rapid middleware iteration
- Pro: Rate limiting and A/B routing happen before expensive backend calls
- Con: Extra network hop adds latency (~5-15ms)
- Con: Two server runtimes to deploy and monitor

**Example (TypeScript):**
```typescript
// Gateway middleware chain
app.use('/api/saju/*',
  authMiddleware,           // JWT verification
  rateLimitMiddleware,      // Tier-based rate limits
  quotaCheckMiddleware,     // Subscription usage quota
  abVariantMiddleware,      // Assign A/B test variant
  proxyToRustBackend        // Forward to Rust service
);
```

### Pattern 3: Expert-Review A/B Testing Pipeline

**What:** Multiple prompt variants produce different 사주 interpretations. Expert reviewers (역학가) score interpretations on 사주 theory adherence. Statistical analysis determines which prompt variant is most accurate. Winning variants become the new default.

**When to use:** Continuously, for all 사주 interpretation prompts. This is the core mechanism for improving AI accuracy over time.

**Trade-offs:**
- Pro: Systematic, measurable improvement in 사주 accuracy
- Pro: Expert knowledge feeds directly into AI prompt optimization
- Con: Requires ongoing expert reviewer engagement (cost, logistics)
- Con: Statistical significance requires sufficient sample volume

**Flow:**
```
User Request
    ↓
A/B Router (gateway) assigns variant_id
    ↓
Saju Engine uses variant-specific prompt template
    ↓
Response returned to user + logged with variant_id
    ↓
Expert Reviewer Panel scores interpretation (weekly batch)
    ↓
Statistical Analysis (accuracy per variant)
    ↓
Winning variant promoted → new default prompt
```

### Pattern 4: Tiered Usage Quota Enforcement

**What:** Subscription tier determines usage quotas (daily/monthly limits per feature). Quotas are enforced at the gateway layer with Redis counters, backed by PostgreSQL for persistence.

**When to use:** Every API request that consumes a countable resource (사주 reading, 궁합 analysis, 질문 consultation).

**Trade-offs:**
- Pro: Fast enforcement via Redis atomic counters
- Pro: Gateway-level enforcement prevents unnecessary backend load
- Con: Redis-PostgreSQL sync requires careful handling of edge cases (e.g., Redis restart)

## Data Flow

### Core Saju Reading Flow

```
[User enters 생년월일시]
    ↓
[Flutter App] → POST /api/saju/reading
    ↓
[TS Gateway]
    ├── Auth check (JWT)
    ├── Quota check (Redis counter for user's tier)
    ├── A/B variant assignment
    ↓
[Rust Backend - Saju Engine]
    ├── Parse birth datetime → lunar/solar conversion
    ├── Calculate 사주팔자 (four pillars) ← deterministic, no AI
    ├── Analyze 오행, 십신, 12운성 ← deterministic, no AI
    ├── Build structured prompt with computed data + variant template
    ├── Call Claude API → natural language interpretation
    ├── Parse + validate AI response
    ├── Request webcomic image from nano banana (async)
    ├── Store reading in PostgreSQL
    ↓
[Response to Flutter App]
    ├── Structured 사주 data (pillars, elements)
    ├── AI interpretation text (formatted)
    ├── Image URL (or placeholder if async)
    ├── Lottie animation trigger data
    ↓
[Flutter renders: webcomic panels + Lottie + text]
```

### In-App Purchase Flow

```
[User selects subscription/purchase in Flutter]
    ↓
[Flutter IAP Plugin] → Apple/Google native purchase flow
    ↓
[Purchase receipt returned to Flutter]
    ↓
[Flutter App] → POST /api/subscription/verify
    ↓
[TS Gateway]
    ├── Auth check
    ├── Forward receipt to Apple/Google server-side verification API
    ├── On success: forward to Rust backend
    ↓
[Rust Backend - Subscription Service]
    ├── Create/update subscription record in PostgreSQL
    ├── Reset/adjust usage quotas
    ├── Return updated entitlements
    ↓
[Flutter App updates local entitlement state]
```

### A/B Testing Data Flow

```
[New 사주 request arrives]
    ↓
[Gateway] → Assign user to experiment variant (sticky assignment via user_id hash)
    ↓
[Rust Backend] → Use variant-specific prompt template
    ↓
[Response stored] → reading_id + variant_id + prompt_version logged
    ↓
[Expert Review Panel] (async, weekly batch)
    ├── Review N random readings per variant
    ├── Score: 사주이론 부합도 (1-5), 해석 자연스러움 (1-5), 실용성 (1-5)
    ↓
[A/B Analysis Service]
    ├── Calculate per-variant accuracy scores
    ├── Statistical significance test (chi-squared / bayesian)
    ├── If winner found → promote variant to default
    ↓
[Prompt Registry updated] → next requests use winning prompt
```

### Key Data Flows

1. **사주 Reading:** Flutter → Gateway (auth+quota+A/B) → Rust Engine (calculate+prompt+AI) → PostgreSQL (store) → Flutter (display)
2. **Subscription:** Flutter → Store API (Apple/Google) → Gateway (receipt verify) → Rust (entitlement update) → PostgreSQL → Flutter
3. **Daily Fortune:** Cron job in Rust → Calculate for active users → Cache in Redis → Flutter polls/pushes on app open
4. **Image Generation:** Rust Engine → nano banana API (async) → S3/Object Storage → CDN URL → Flutter

## Scaling Considerations

| Scale | Architecture Adjustments |
|-------|--------------------------|
| 0-10k users | Single instance of each service. Rust backend handles all domains in one binary. Gateway is one Node.js process. PostgreSQL on managed service (e.g., AWS RDS). Redis for caching. This is sufficient for launch and early growth. |
| 10k-100k users | Horizontally scale Rust backend (stateless, easy to replicate). Add read replicas for PostgreSQL. Cache daily/monthly fortunes aggressively (most users read the same content type). Queue image generation requests (nano banana) via task queue to avoid blocking. |
| 100k+ users | Separate Rust crates into independent microservices if needed (saju-engine, subscription, user). Add CDN for generated images. Consider pre-generating popular fortune content. Shard A/B test data by experiment. |

### Scaling Priorities

1. **First bottleneck -- Claude API latency and rate limits:** Each 사주 reading requires a Claude API call (~2-5 seconds). At scale, this is the primary bottleneck. Mitigation: cache identical readings (same birth data + same prompt version = same result), queue requests during peak, consider pre-generating daily fortunes in batch.
2. **Second bottleneck -- Image generation throughput:** nano banana image generation adds latency. Mitigation: generate images asynchronously, cache aggressively (same 사주 profile type = reusable imagery), use placeholder Lottie animations while images load.
3. **Third bottleneck -- PostgreSQL write volume:** Every reading creates a row. Mitigation: batch inserts for daily fortune generation, partition tables by date, archive old readings.

## Anti-Patterns

### Anti-Pattern 1: Letting AI Calculate Saju

**What people do:** Send raw birth date to Claude and ask it to calculate 사주팔자 (four pillars), 오행 (five elements), etc.
**Why it's wrong:** LLMs hallucinate mathematical/calendar calculations. 만세력 (10,000-year calendar) lookup requires exact table data. A wrong 천간 or 지지 invalidates the entire reading.
**Do this instead:** Calculate all 사주 data deterministically in Rust using verified 만세력 tables. Only send the pre-computed results to Claude for natural-language interpretation.

### Anti-Pattern 2: Business Logic in the Gateway

**What people do:** Put subscription validation, 사주 calculation routing, or A/B experiment logic in the TypeScript gateway.
**Why it's wrong:** The gateway becomes a second backend, duplicating domain logic across two languages. Testing and maintenance complexity increases.
**Do this instead:** Gateway handles only cross-cutting concerns: auth, rate limiting, receipt forwarding, A/B variant assignment (simple hash). All domain logic stays in Rust.

### Anti-Pattern 3: Monolithic Prompt Templates

**What people do:** Use a single large prompt template for all 사주 reading types (기본운세, 궁합, 질문상담) with conditional blocks.
**Why it's wrong:** Prompt engineering for 사주 is nuanced. Different reading types need different context framing, different example formats, and different output structures. A monolithic prompt degrades accuracy across all types.
**Do this instead:** Maintain separate prompt template families per reading type. Each can be independently A/B tested and optimized. Share common 사주 context injection as a composable module.

### Anti-Pattern 4: Client-Side Entitlement Trust

**What people do:** Check subscription status only on the Flutter client and send unrestricted API requests.
**Why it's wrong:** Client-side checks are trivially bypassed. Users can modify app state to unlock premium features.
**Do this instead:** Enforce all quota and entitlement checks server-side (gateway + backend). Client-side checks are for UX only (show/hide UI elements), never for access control.

## Integration Points

### External Services

| Service | Integration Pattern | Notes |
|---------|---------------------|-------|
| **Claude API** | Rust HTTP client → Claude Messages API (REST). Structured prompts with system/user messages. Response streaming optional for long readings. | Rate limits per API tier. Implement retry with exponential backoff. Cache identical readings. Budget ~$0.01-0.05 per reading at Sonnet tier. |
| **nano banana** | Rust HTTP client → nano banana image generation API. Async fire-and-forget with callback/polling. | Latency 5-30s per image. Generate asynchronously. Store results in object storage. Cache by 사주 profile archetype. |
| **Apple App Store (IAP)** | Gateway → Apple `verifyReceipt` endpoint (or App Store Server API v2). Server-to-server receipt validation. | Use App Store Server Notifications v2 for subscription lifecycle events (renewal, cancellation, billing issues). |
| **Google Play Billing** | Gateway → Google Play Developer API. Server-side purchase/subscription verification. | Use Real-time Developer Notifications (RTDN) via Pub/Sub for subscription events. |
| **Firebase (optional)** | Flutter SDK for push notifications, analytics, crash reporting. | Not required for core 사주 logic. Useful for engagement (daily fortune push notifications). |
| **Redis** | TS Gateway + Rust Backend both connect. Gateway: rate limit counters, session cache. Backend: reading cache, daily fortune cache. | Use Redis Cluster for HA in production. Separate logical databases for gateway vs backend concerns. |

### Internal Boundaries

| Boundary | Communication | Notes |
|----------|---------------|-------|
| **Flutter App <-> TS Gateway** | HTTPS REST (JSON). JWT bearer tokens. | OpenAPI spec shared between Flutter codegen and gateway routes. App pins certificate in production. |
| **TS Gateway <-> Rust Backend** | Internal HTTP or gRPC. No auth needed (internal network). Gateway adds `X-User-Id`, `X-Variant-Id` headers. | gRPC preferred for type safety and performance. HTTP acceptable for simplicity at launch. |
| **Rust Backend <-> PostgreSQL** | SQLx (compile-time checked queries). Connection pooling via deadpool-postgres or SQLx pool. | Migrations managed via SQLx CLI. All 사주 reading data uses JSONB for flexible schema evolution. |
| **Rust Backend <-> Claude API** | Outbound HTTPS. Rust async HTTP client (reqwest). | Timeout at 30s. Circuit breaker for API outages. Fallback: return cached/pre-generated reading with disclaimer. |
| **Rust Backend <-> nano banana** | Outbound HTTPS. Async with task queue. | Non-blocking. Reading is returned to user before image is ready. Image URL updated via polling or push. |

## Build Order

Build order based on dependency analysis. Each phase depends on the prior phase being functional.

```
Phase 1: Foundation
├── PostgreSQL schema + migrations
├── Rust workspace scaffold (saju-common, saju-api)
├── Rust user service (registration, auth)
├── TS Gateway scaffold (auth middleware, proxy)
├── Flutter app scaffold (navigation, auth screens)
└── Dependency: None (greenfield start)

Phase 2: Core Saju Engine
├── 만세력 (10,000-year calendar) data + lookup tables in Rust
├── 사주팔자 four pillars calculation
├── 오행/십신 analysis logic
├── Claude AI client + prompt templates (기본운세 first)
├── Gateway routing to Rust backend
├── Flutter 사주 input screen + result display
└── Dependency: Phase 1 (user auth, DB, gateway)

Phase 3: Monetization
├── Subscription service in Rust (tier management, quota tracking)
├── IAP receipt verification in Gateway (Apple + Google)
├── Quota enforcement middleware in Gateway
├── Flutter subscription UI + IAP flow
├── 건별 (per-reading) purchase flow
└── Dependency: Phase 2 (working readings to monetize)

Phase 4: Content Expansion
├── 궁합 (compatibility) prompt templates + Flutter screens
├── 오늘의 운세 (daily fortune) cron + cache + Flutter screen
├── 이번달 운세 (monthly fortune) generation + Flutter screen
├── 질문형 상담 (Q&A consultation) flow
└── Dependency: Phase 2 (saju engine), Phase 3 (quota enforcement)

Phase 5: Visual Experience
├── nano banana integration for webcomic imagery
├── Lottie animation integration across Flutter screens
├── Image caching + CDN setup
├── Onboarding flow with visual storytelling
└── Dependency: Phase 2 (readings to illustrate), Phase 4 (all content types)

Phase 6: Accuracy Optimization
├── A/B testing framework in Rust
├── Expert review panel tooling (admin interface)
├── Variant assignment in Gateway
├── Statistical analysis pipeline
├── Prompt version management
└── Dependency: Phase 2 (readings to test), Phase 4 (all reading types)
```

**Critical path:** Phase 1 → Phase 2 → Phase 3. Everything else can be parallelized after Phase 2.

**Build order rationale:**
- Phase 1-2 delivers a working 사주 reading end-to-end (the core value proposition)
- Phase 3 enables revenue before investing in content expansion
- Phase 4-5 can proceed in parallel once the core engine works
- Phase 6 requires sufficient reading volume to be statistically meaningful, so it comes last

## Sources

- 사주 domain knowledge: Traditional Korean 명리학 (Four Pillars of Destiny / BaZi) theory with 만세력 calendar system
- Claude API: Anthropic Messages API documentation (structured prompts, system messages, streaming)
- Flutter IAP: RevenueCat / official `in_app_purchase` plugin patterns for cross-platform subscription management
- Apple/Google server-side verification: App Store Server API v2, Google Play Developer API v3
- Rust web frameworks: Axum (preferred for async, tower middleware ecosystem) or Actix-Web
- A/B testing methodology: Bayesian A/B testing for low-volume experiments (appropriate for expert-review-based scoring)

---
*Architecture research for: AI-powered Korean fortune-telling (사주) mobile application*
*Researched: 2026-03-26*
