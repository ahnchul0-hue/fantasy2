# Stack Research

**Domain:** AI-powered Korean fortune-telling (사주) mobile application
**Researched:** 2026-03-26
**Confidence:** HIGH

## Recommended Stack

### Core Technologies (Fixed by PROJECT.md)

| Technology | Version | Purpose | Why This Stack |
|------------|---------|---------|----------------|
| **Rust** | 1.85+ (stable) | Backend core services (사주 engine, user, subscription, A/B test) | Memory safety, high performance, zero-cost abstractions. Handles compute-heavy 만세력 calculations without GC pauses. Long-running server processes benefit from Rust's reliability |
| **TypeScript** | 5.7+ | API gateway layer between Flutter and Rust | Rapid middleware development (auth, rate limiting, IAP verification). Rich npm ecosystem for JWT, validation, webhook handling. Faster iteration than Rust for gateway-layer logic |
| **Flutter** | 3.32+ / Dart 3.8+ | Cross-platform mobile app (iOS + Android) | Single codebase for both platforms. Strong animation support (Lottie). Mature in-app purchase and push notification ecosystem |
| **PostgreSQL** | 16+ | Primary database | JSONB for flexible 사주 data structures (팔자, 대운, 세운). Row-level security. Excellent indexing for time-series fortune data |

### Rust Backend Stack

| Library | Version | Purpose | Why Recommended | Confidence |
|---------|---------|---------|-----------------|------------|
| **axum** | 0.8.x | HTTP web framework | Built by Tokio team. Composable handler functions, Tower middleware ecosystem. Simpler mental model than actix-web with comparable performance. New projects in 2026 default to axum | HIGH |
| **tokio** | 1.43+ (LTS) | Async runtime | De facto standard async runtime. LTS releases ensure stability (1.43 LTS until Mar 2026, 1.47 LTS until Sep 2026). Required by axum, sqlx, and most async crates | HIGH |
| **sqlx** | 0.8.x | Database access (async, compile-time checked SQL) | Async-native, compile-time query verification against actual DB schema. No DSL to learn -- write real SQL. Built-in connection pooling. Perfect for a team that wants safety without ORM overhead | HIGH |
| **serde** + **serde_json** | 1.x | Serialization/deserialization | Universal Rust serialization. Required by virtually every crate in the ecosystem. Zero-overhead JSON handling for API responses and 사주 data structures | HIGH |
| **chrono** + **chrono-tz** | 0.4.x + 0.10.x | Date/time with timezone support | 사주 calculation requires precise date/time with Korean timezone (Asia/Seoul). chrono-tz provides IANA timezone database. Critical for 음력/양력 conversion and 시주 (birth hour) calculation | HIGH |
| **argon2** | 0.5.x | Password hashing | Winner of Password Hashing Competition. OWASP-recommended (m=19MiB, t=2, p=1). Industry standard for credential storage | HIGH |
| **jsonwebtoken** | 9.x | JWT token handling | Most mature Rust JWT library. Supports RS256/HS256. Used for stateless auth between API gateway and backend | HIGH |
| **tracing** + **tracing-subscriber** | 0.1.x + 0.3.x | Structured logging and observability | Rust ecosystem standard for instrumentation. Unified logging + span-based tracing. Async-aware. Integrates with OpenTelemetry for production observability | HIGH |
| **tracing-opentelemetry** + **opentelemetry** | 0.28.x + 0.28.x | Distributed tracing export | Export traces to Jaeger/Grafana Tempo. Essential for debugging across TS gateway + Rust services. CNCF standard | HIGH |
| **redis** | 1.0.x | Redis client (async) | Enable `tokio-comp` feature for async support. Used for caching 사주 results, rate limiting state, session data. Multiplexed connections for high throughput | HIGH |
| **reqwest** | 0.12.x | HTTP client | For calling Claude API, nano banana API, App Store/Play Store receipt validation APIs. Built on hyper, async-native with connection pooling | HIGH |
| **tower** + **tower-http** | 0.5.x + 0.6.x | Middleware layer | CORS, compression, request ID, timeout, rate limiting middleware. Shared middleware ecosystem with axum | HIGH |
| **uuid** | 1.x | UUID generation | v4 UUIDs for user IDs, reading IDs, transaction IDs. Maps directly to PostgreSQL UUID type via sqlx | HIGH |
| **thiserror** + **anyhow** | 2.x + 1.x | Error handling | thiserror for library-style typed errors in domain logic. anyhow for application-level error propagation. Clean separation of concerns | HIGH |

### Rust Saju-Specific Libraries

| Library | Version | Purpose | Why Recommended | Confidence |
|---------|---------|---------|-----------------|------------|
| **Custom 만세력 engine** | N/A (build from scratch) | 천간/지지/오행 calculation, 음력-양력 conversion | No production-ready Rust 만세력 library exists. JavaScript libraries (manseryeok-js) exist but must be ported to Rust for performance and type safety. This is core IP -- should be owned, not imported | HIGH |
| **lunar-calendar data tables** | N/A (embedded) | 음력/양력 conversion lookup tables (1900-2100) | Port lookup tables from manseryeok-js or korean_lunar_calendar_py. Embed as static data in Rust binary. No external dependency for core calculation | HIGH |

**Note on 만세력 engine**: The manseryeok-js library (github.com/urstory/manseryeok-js) and korean_lunar_calendar_py (github.com/usingsky/korean_lunar_calendar_py) provide reference implementations for porting. The Rust implementation should cover: 천간(10 Heavenly Stems), 지지(12 Earthly Branches), 오행(Five Elements) relationships, 십성(Ten Gods), 지장간(Hidden Stems), 대운/세운/월운/일운 calculation.

### TypeScript API Gateway Stack

| Library | Version | Purpose | Why Recommended | Confidence |
|---------|---------|---------|-----------------|------------|
| **Hono** | 4.x | HTTP framework | Ultralight (7.6KB gzip), TypeScript-first, Web Standards based. Faster startup than Fastify. Built-in middleware for auth, CORS, rate limiting. Zod integration is first-class. Ideal for a thin gateway layer that proxies to Rust | HIGH |
| **Zod** | 3.24.x | Runtime validation + type inference | TypeScript-first schema validation. Infers types from schemas (no duplication). Integrates directly with Hono via @hono/zod-validator. Validates request bodies, query params, headers | HIGH |
| **@hono/zod-validator** | 0.7.x | Hono + Zod middleware | Official integration. Type-safe request validation in route handlers. Automatic error responses for invalid input | HIGH |
| **jose** | 6.x | JWT verification | Standards-compliant JWT/JWE/JWS library. Lighter than jsonwebtoken npm package. Verifies tokens issued by Rust backend | HIGH |
| **ioredis** | 5.x | Redis client | For rate limiting state, session lookup, A/B test variant caching. Cluster support, Lua scripting, pipeline batching | HIGH |
| **zod-openapi** + **@hono/zod-openapi** | 4.x | OpenAPI spec generation | Auto-generates API documentation from Zod schemas. Keeps docs in sync with code. Essential for Flutter client SDK generation | MEDIUM |
| **pino** | 9.x | Structured logging | Fastest Node.js logger. JSON output for log aggregation. Async I/O avoids blocking event loop | HIGH |

### Flutter Mobile App Stack

| Library | Version | Purpose | Why Recommended | Confidence |
|---------|---------|---------|-----------------|------------|
| **flutter_riverpod** + **riverpod_annotation** | 3.x + 2.x | State management | Compile-time safety, built-in async handling (AsyncNotifier), auto-retry on network failures. @riverpod macro reduces boilerplate. De facto standard for new Flutter projects in 2026 | HIGH |
| **riverpod_generator** | 3.x | Code generation for Riverpod | Generates provider boilerplate from annotations. Reduces manual wiring errors | HIGH |
| **go_router** | 14.x+ | Navigation/routing | Official Flutter team package. Declarative URL-based routing, deep link support, fragment handling. Required for proper iOS/Android deep linking | HIGH |
| **dio** | 5.x | HTTP client | Interceptors for auth token injection, retry logic, logging. FormData support. More configurable than http package for complex API communication | HIGH |
| **lottie** | 3.x | Lottie animation rendering | Pure Dart implementation. Renders After Effects animations on all platforms. Supports Lottie.asset, Lottie.network, Lottie.memory. Critical for the app's animation-driven UX | HIGH |
| **cached_network_image** | 3.x | Image caching and display | Caches web-sourced images (웹툰 illustrations from nano banana) to disk. Placeholder and error widget support. Reduces bandwidth and improves perceived performance | HIGH |
| **purchases_flutter** (RevenueCat) | 8.x | In-app purchases + subscriptions | Handles App Store + Google Play billing, receipt validation, subscription lifecycle, entitlement management. Built-in analytics dashboard. 2x faster setup vs raw in_app_purchase. Manages the 4-tier subscription model (무료/건별/일반/프리미엄) | HIGH |
| **firebase_messaging** | 15.x | Push notifications | FCM integration for 오늘의 운세 daily push. Platform-specific permission handling. Background message processing | HIGH |
| **firebase_core** | 3.x | Firebase base SDK | Required by firebase_messaging. Firebase project initialization | HIGH |
| **flutter_local_notifications** | 18.x | Local notification display | Shows notifications when app is in foreground (FCM doesn't do this by default). Scheduled notifications for daily 운세 reminders | HIGH |
| **flutter_secure_storage** | 9.x | Secure credential storage | Stores JWT tokens, refresh tokens in platform keychain (iOS Keychain / Android Keystore). Encrypted at rest | HIGH |
| **sign_in_with_apple** | 6.x | Apple Sign In | Required by App Store policy if any social login is offered. Flutter bridge for iOS/macOS Apple ID auth | HIGH |
| **google_sign_in** | 6.x | Google Sign In | Standard social login for Android users. Works on iOS too | HIGH |
| **kakao_flutter_sdk** | 1.9.x | Kakao Login | Essential for Korean market. 카카오 is the dominant social platform in Korea. Not including it would lose significant user conversion | HIGH |
| **freezed** + **json_serializable** | 2.x + 6.x | Immutable data models + JSON serialization | freezed generates immutable model classes with copyWith, equality. json_serializable handles JSON mapping. Used together for API response models (사주 결과, 운세 데이터) | HIGH |
| **build_runner** | 2.x | Code generation runner | Runs freezed, json_serializable, riverpod_generator code generation | HIGH |
| **flutter_dotenv** | 5.x | Environment configuration | Load API endpoints, feature flags from .env files. Separate configs for dev/staging/prod | MEDIUM |
| **intl** | 0.19.x | Internationalization | Date formatting in Korean locale. Number formatting for 원 currency display | HIGH |

### PostgreSQL Extensions & Tools

| Technology | Version | Purpose | Why Recommended | Confidence |
|------------|---------|---------|-----------------|------------|
| **PgBouncer** | 1.23+ | Connection pooling | De facto standard for PostgreSQL connection pooling. Transaction-mode pooling reduces connection overhead. Essential when Rust services scale horizontally | HIGH |
| **pgcrypto** extension | Built-in | Encryption at rest | Encrypt sensitive 사주 data (생년월일시) in database. Column-level encryption for PII compliance | MEDIUM |
| **pg_stat_statements** extension | Built-in | Query performance monitoring | Identifies slow queries. Essential for optimizing 사주 result lookups and subscription checks | HIGH |
| **JSONB columns** | Native | Flexible 사주 data storage | 사주 해석 results vary in structure (팔자, 궁합, 운세 each have different schemas). JSONB allows flexible storage with GIN indexing for queries | HIGH |

### AI Integration

| Technology | Version | Purpose | Why Recommended | Confidence |
|------------|---------|---------|-----------------|------------|
| **Claude Messages API** (direct HTTP) | 2024-01-01+ | AI 사주 interpretation | No official Rust SDK from Anthropic. Use reqwest to call Messages API directly. Gives full control over streaming, retry logic, token counting. Build a thin wrapper crate internally | HIGH |
| **Prompt template engine** (custom) | N/A | Structured prompt management | Build a template system for 사주 prompts (팔자 분석, 궁합, 운세, 질문 상담). Parameterize with 사주 calculation results. Version prompts for A/B testing. No off-the-shelf solution fits this domain | HIGH |
| **Nano Banana Pro API** (Gemini 3 Pro Image) | gemini-3-pro-image-preview | 웹툰/Lottie-style image generation | Google's premier image generation API (2026). 4K resolution, multi-image composition, text rendering. Use for 웹툰식 캐릭터 illustrations and onboarding imagery. REST API via reqwest | HIGH |
| **Nano Banana 2 API** (Gemini 3.1 Flash Image) | gemini-3.1-flash-image-preview | Fast image generation for daily content | Faster/cheaper than Pro for daily 운세 imagery. Good for routine illustration generation where studio quality isn't needed | MEDIUM |

### Infrastructure & DevOps

| Technology | Purpose | Why Recommended | Confidence |
|------------|---------|-----------------|------------|
| **Docker** + multi-stage builds | Container packaging | Rust multi-stage builds with cargo-chef for dependency caching. musl target for static binaries. Final image < 20MB | HIGH |
| **GitHub Actions** | CI/CD pipeline | Separate workflows: ci.yml (test+lint), build.yml (Docker), deploy.yml (production). rust-cache action for 60%+ build time savings | HIGH |
| **AWS ECS Fargate** or **GCP Cloud Run** | Container orchestration | Serverless container hosting. Auto-scaling for traffic spikes (신년운세 surge). No Kubernetes complexity for a small team | HIGH |
| **AWS RDS** or **Cloud SQL** | Managed PostgreSQL | Automated backups, point-in-time recovery, read replicas. Avoid self-managing PostgreSQL | HIGH |
| **Redis Cloud** or **ElastiCache** | Managed Redis | Session cache, rate limiting, 사주 result caching. Managed service reduces operational burden | HIGH |
| **AWS S3** or **GCS** | Object storage | Generated 웹툰 images, Lottie JSON files, user-uploaded content. CDN-backed for fast delivery to mobile clients | HIGH |
| **CloudFront** or **Cloud CDN** | CDN | Edge-cached image delivery. Critical for 웹툰 illustrations and Lottie animation files loaded by Flutter app | HIGH |
| **Sentry** | Error tracking | Real-time error monitoring for both Rust backend and Flutter app. Stack traces, breadcrumbs, release tracking | HIGH |
| **Grafana** + **Prometheus** | Metrics + dashboards | Application metrics (API latency, 사주 calculation time, AI response time). Business metrics (conversion rates, subscription churn) | HIGH |
| **Grafana Tempo** or **Jaeger** | Distributed tracing | End-to-end request tracing: Flutter -> TS gateway -> Rust backend -> Claude API. Essential for debugging AI latency issues | MEDIUM |

## What NOT to Use

| Avoid | Why | Use Instead |
|-------|-----|-------------|
| **actix-web** | Steeper learning curve (actor model legacy), smaller ecosystem than axum in 2026, less composable middleware. Performance difference is negligible (10-15%) for this workload | **axum** 0.8 |
| **Diesel** | Sync-first design. diesel-async feels bolted on. Dynamic queries are painful -- 사주 data has varying structures that need flexible query building | **sqlx** with compile-time checked raw SQL |
| **SeaORM** | Unnecessary abstraction layer over sqlx. Adds ORM boilerplate without clear benefit for a team writing direct SQL. Performance overhead for no gain | **sqlx** directly |
| **Express.js** | Outdated callback-style API. No built-in TypeScript support. Slower than Hono/Fastify. Massive dependency tree for a thin gateway | **Hono** |
| **Fastify** | Heavier than needed for a pure gateway layer (178KB vs 7.6KB). Plugin system is overkill when Rust handles business logic. Slower cold start | **Hono** |
| **Provider** (Flutter) | Legacy state management. Riverpod is the official successor by the same author. Provider has runtime errors that Riverpod catches at compile time | **Riverpod 3.0** |
| **BLoC** | Excessive boilerplate (Event/State/Bloc classes per feature). Riverpod 3.0 achieves same separation with less code. BLoC is declining in adoption for new projects | **Riverpod 3.0** |
| **GetX** (Flutter) | Magical global state, poor testability, violates Flutter conventions. Widely criticized in Flutter community for encouraging bad patterns | **Riverpod 3.0** |
| **in_app_purchase** (raw Flutter plugin) | Only handles purchase flow, not subscription lifecycle. No receipt validation, no entitlement sync, no analytics. Building this yourself takes months | **RevenueCat** (purchases_flutter) |
| **Supabase** | Adds unnecessary abstraction. Project already has Rust + PostgreSQL. Supabase would duplicate auth, DB access, and add vendor lock-in | Custom Rust services + PostgreSQL directly |
| **Firebase Auth** | Korean market needs 카카오 login as primary. Firebase Auth's Kakao support is limited. Better to implement auth in Rust with dedicated Kakao SDK | Custom auth in Rust + kakao_flutter_sdk |
| **time** crate (Rust) | Less ecosystem support than chrono for timezone operations. chrono-tz provides IANA database needed for Asia/Seoul. Most Rust crates expect chrono types | **chrono** + **chrono-tz** |
| **log** crate (Rust) | Basic logging without span-based tracing. No async context propagation. tracing is strictly superior and backward-compatible with log | **tracing** |

## Alternatives Considered

| Recommended | Alternative | When to Use Alternative |
|-------------|-------------|-------------------------|
| axum 0.8 | actix-web 4 | If team has existing actix-web expertise. If raw throughput is critical (10-15% faster under extreme load) |
| sqlx | SeaORM 2.0 | If team prefers ActiveRecord pattern over raw SQL. If rapid prototyping speed matters more than query control |
| Hono | Fastify | If gateway needs complex plugin ecosystem (OAuth2 providers, GraphQL federation). If Node.js cluster mode is needed |
| Riverpod 3.0 | BLoC | If team has existing BLoC codebase. If strict event-sourcing pattern is required for audit trails |
| RevenueCat | in_app_purchase + custom server | If RevenueCat's pricing becomes prohibitive at scale (>$10K/month revenue). If full control over receipt validation is needed |
| chrono | time | If minimizing dependency tree size is critical. time has fewer transitive dependencies |
| Custom Claude wrapper | anthropic-sdk-rust (community) | If prototyping quickly and don't need fine-grained control over API calls. Community SDKs may be sufficient for initial development |
| PgBouncer | SQLx built-in pool | For early development with single Rust service. PgBouncer becomes necessary when horizontally scaling services |

## Stack Patterns by Variant

**If AI response latency is a bottleneck:**
- Use Redis to cache 사주 analysis results keyed by (생년월일시 + analysis_type + prompt_version)
- Implement streaming responses from Claude API through to Flutter via Server-Sent Events
- Pre-generate 오늘의 운세 content in batch jobs during off-peak hours
- Because: Claude API calls are 2-5 seconds. Caching repeat queries saves cost and latency

**If image generation is slow:**
- Pre-generate 웹툰 illustrations in batch and store in S3/GCS
- Use Nano Banana 2 (Flash) for time-sensitive content, Pro for premium quality
- Cache Lottie JSON files aggressively on CDN with long TTL
- Because: Image generation is expensive and slow. Pre-generation amortizes cost

**If Korean user acquisition is the priority:**
- Kakao Login must be the primary (not secondary) social login option
- Implement 카카오톡 share for viral 궁합 results
- Support Naver Login as secondary option (naver_login_sdk)
- Because: Kakao dominates Korean mobile ecosystem. 카카오 login conversion is 3-5x higher than Google/Apple in Korea

**If scaling beyond single server:**
- Add PgBouncer in front of PostgreSQL
- Split Rust backend into separate services (saju-engine, user-service, subscription-service)
- Use gRPC (tonic crate) for inter-service communication instead of HTTP
- Because: gRPC is 2-10x faster than JSON/HTTP for internal service communication

## Version Compatibility

| Package A | Compatible With | Notes |
|-----------|-----------------|-------|
| axum 0.8.x | tokio 1.43+ | axum requires tokio runtime. Use LTS tokio versions |
| axum 0.8.x | tower 0.5.x + tower-http 0.6.x | Shared middleware layer. Version must match |
| sqlx 0.8.x | tokio 1.x | Enable `runtime-tokio` feature |
| sqlx 0.8.x | PostgreSQL 12+ | Compile-time checking requires running PostgreSQL instance |
| chrono 0.4.x | sqlx 0.8.x | sqlx has built-in chrono type support via `chrono` feature flag |
| Riverpod 3.x | Flutter 3.32+ / Dart 3.8+ | riverpod_generator requires Dart 3.8+ for macro support |
| go_router 14.x | Flutter 3.32+ / Dart 3.8+ | Updated minimum SDK requirement |
| Hono 4.x | Node.js 20+ / Bun 1.x | Runs on Node, Bun, Deno, Cloudflare Workers |
| @hono/zod-validator 0.7.x | Zod 3.24.x + Hono 4.x | Requires both dependencies |
| purchases_flutter 8.x | Flutter 3.x | RevenueCat SDK requires iOS 15+ / Android API 24+ |

## Installation

### Rust Backend

```toml
# Cargo.toml
[dependencies]
# Web framework
axum = "0.8"
axum-extra = { version = "0.10", features = ["typed-header"] }
tokio = { version = "1.43", features = ["full"] }
tower = "0.5"
tower-http = { version = "0.6", features = ["cors", "compression-gzip", "trace", "request-id", "timeout"] }

# Database
sqlx = { version = "0.8", features = ["runtime-tokio", "tls-rustls", "postgres", "chrono", "uuid", "json"] }

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Date/time (사주 calculation)
chrono = { version = "0.4", features = ["serde"] }
chrono-tz = "0.10"

# Auth
argon2 = "0.5"
jsonwebtoken = "9"

# Observability
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
tracing-opentelemetry = "0.28"
opentelemetry = "0.28"
opentelemetry-otlp = "0.28"

# Redis
redis = { version = "1.0", features = ["tokio-comp", "connection-manager"] }

# HTTP client (Claude API, nano banana API)
reqwest = { version = "0.12", features = ["json", "stream", "rustls-tls"] }

# Utilities
uuid = { version = "1", features = ["v4", "serde"] }
thiserror = "2"
anyhow = "1"
dotenvy = "0.15"
```

### TypeScript API Gateway

```bash
# Core
npm install hono @hono/node-server zod @hono/zod-validator

# Auth & Security
npm install jose

# Redis
npm install ioredis

# Logging
npm install pino pino-pretty

# OpenAPI (optional)
npm install @hono/zod-openapi

# Dev dependencies
npm install -D typescript @types/node tsx vitest
```

### Flutter App

```yaml
# pubspec.yaml
dependencies:
  flutter:
    sdk: flutter

  # State management
  flutter_riverpod: ^3.0.0
  riverpod_annotation: ^2.6.0

  # Navigation
  go_router: ^14.0.0

  # Networking
  dio: ^5.7.0

  # Animation
  lottie: ^3.1.0

  # Image handling
  cached_network_image: ^3.4.0

  # In-app purchases
  purchases_flutter: ^8.0.0

  # Push notifications
  firebase_core: ^3.0.0
  firebase_messaging: ^15.0.0
  flutter_local_notifications: ^18.0.0

  # Auth
  flutter_secure_storage: ^9.2.0
  sign_in_with_apple: ^6.1.0
  google_sign_in: ^6.2.0
  kakao_flutter_sdk: ^1.9.0

  # Data models
  freezed_annotation: ^2.4.0
  json_annotation: ^4.9.0

  # Utilities
  intl: ^0.19.0
  flutter_dotenv: ^5.2.0

dev_dependencies:
  flutter_test:
    sdk: flutter

  # Code generation
  build_runner: ^2.4.0
  freezed: ^2.5.0
  json_serializable: ^6.8.0
  riverpod_generator: ^3.0.0
  riverpod_lint: ^3.0.0

  # Testing
  mocktail: ^1.0.0
```

## Sources

- [Rust Web Frameworks in 2026: Axum vs Actix Web](https://aarambhdevhub.medium.com/rust-web-frameworks-in-2026-axum-vs-actix-web-vs-rocket-vs-warp-vs-salvo-which-one-should-you-2db3792c79a2) -- Framework comparison
- [Axum 0.8.0 Announcement](https://tokio.rs/blog/2025-01-01-announcing-axum-0-8-0) -- Latest axum release details
- [Rust ORMs in 2026: Diesel vs SQLx vs SeaORM](https://aarambhdevhub.medium.com/rust-orms-in-2026-diesel-vs-sqlx-vs-seaorm-vs-rusqlite-which-one-should-you-actually-use-706d0fe912f3) -- ORM comparison
- [Hono vs Fastify](https://betterstack.com/community/guides/scaling-nodejs/hono-vs-fastify/) -- TS framework comparison
- [Best Flutter State Management Libraries 2026](https://foresightmobile.com/blog/best-flutter-state-management) -- Riverpod recommendation
- [Riverpod Best Practices 2026](https://dcm.dev/blog/2026/03/25/inside-riverpod-source-code-guide-dcm-rules) -- Riverpod patterns
- [Flutter In-App Purchases with RevenueCat](https://medium.com/blocship/in-app-purchases-with-revenue-cat-flutter-2025-36adbef2c2d5) -- IAP integration
- [Nano Banana Pro API Guide 2026](https://www.atlascloud.ai/blog/guides/how-to-use-nano-banana-pro-api-the-complete-guide-in-2026) -- Image generation API
- [Nano Banana AI Image Generator 2026](https://www.aifreeapi.com/en/posts/nano-banana-ai-image-generator) -- Model variants and pricing
- [manseryeok-js](https://github.com/urstory/manseryeok-js) -- Reference implementation for 만세력 calculation
- [korean_lunar_calendar_py](https://github.com/usingsky/korean_lunar_calendar_py) -- Python reference for lunar calendar conversion
- [Rust Observability with OpenTelemetry](https://dasroot.net/posts/2026/01/rust-observability-opentelemetry-tokio/) -- Tracing setup
- [PgBouncer Connection Pooling](https://oneuptime.com/blog/post/2026-02-02-postgresql-pgbouncer-pooling/view) -- PostgreSQL pooling
- [Docker + Rust CI/CD Best Practices](https://docs.docker.com/guides/rust/configure-ci-cd/) -- Deployment patterns
- [Rust JWT Authentication with Axum](https://conzit.com/post/mastering-jwt-authentication-in-rust-with-axum-framework) -- Auth implementation

---
*Stack research for: AI 사주 (Korean fortune-telling) mobile app*
*Researched: 2026-03-26*
