# Phase 1: Project Infrastructure & Database - Research

**Researched:** 2026-03-26
**Phase:** 01-project-infrastructure-database
**Question:** "What do I need to know to PLAN this phase well?"

---

## 1. Phase Scope & Boundaries

### What This Phase Delivers
A fully buildable, testable, deployable project foundation with zero user-facing features. After this phase:
- `cargo build` compiles all 7 Rust crates
- `npm run build` produces a working TS gateway
- `flutter build` completes for iOS/Android
- `docker-compose up` starts Postgres, Redis, Rust backend, TS gateway
- Database migrations run and schema matches design
- CI pipeline validates lint, typecheck, test for all three languages

### What This Phase Does NOT Deliver
- No authentication (Phase 2)
- No saju calculation logic (Phase 3)
- No AI integration (Phase 5)
- No business logic in any crate beyond skeleton structs and health check endpoints
- No Kubernetes manifests (production orchestration is deferred)

### Downstream Dependencies (Why This Matters)
| Consumer | What They Need From Phase 1 |
|----------|----------------------------|
| Phase 2 (Auth) | `users` table, saju-user crate scaffold, JWT infrastructure in gateway, Flutter auth screen scaffold |
| Phase 3 (Manseryeok) | `saju_profiles` table, saju-engine crate scaffold, saju-common shared types |
| Phase 5 (AI) | All DB tables, all crate scaffolds, gateway routing infrastructure |
| Phase 6 (Payment) | `subscriptions` + `usage_quotas` tables, saju-subscription crate scaffold |
| Phase 10 (QA/AB) | `ab_experiments` table, saju-ab crate scaffold |

---

## 2. Monorepo Structure

### Decided Structure (D-01)
```
saju/
├── apps/
│   └── mobile/                    # Flutter app
│       ├── lib/
│       │   ├── core/              # Theme, constants, app config
│       │   ├── features/          # Feature modules (empty scaffolds)
│       │   ├── shared/            # Shared widgets, Lottie wrappers
│       │   └── data/              # API client, models, repositories
│       ├── assets/
│       │   ├── lottie/
│       │   └── images/
│       └── pubspec.yaml
├── services/
│   ├── gateway/                   # TypeScript API Gateway
│   │   ├── src/
│   │   │   ├── middleware/
│   │   │   ├── routes/
│   │   │   ├── validators/
│   │   │   └── services/
│   │   ├── package.json
│   │   └── tsconfig.json
│   └── backend/                   # Rust Backend
│       ├── crates/
│       │   ├── saju-common/
│       │   ├── saju-api/
│       │   ├── saju-engine/
│       │   ├── saju-user/
│       │   ├── saju-subscription/
│       │   ├── saju-ab/
│       │   └── saju-image/
│       ├── migrations/
│       └── Cargo.toml             # Workspace manifest
├── infra/
│   ├── docker/                    # Dockerfiles per service
│   └── k8s/                       # Placeholder for prod (future)
├── docs/
│   ├── api/                       # OpenAPI specs (D-05)
│   └── saju/                      # Domain docs
├── .github/
│   └── workflows/                 # CI pipeline (D-14)
└── docker-compose.yml
```

### Planning Considerations
- **Root-level tooling**: Need `.editorconfig`, `.gitignore` (Rust + Node + Flutter + IDE files), `.pre-commit-config.yaml` for hooks (D-07).
- **Git Flow setup** (D-06): Initialize `main` and `develop` branches. All Phase 1 work happens on `develop` or feature branches off `develop`.
- **OpenAPI schema location** (D-05): `docs/api/openapi.yaml` as the single source of truth for shared types. Codegen scripts for Rust (via `openapi-generator`) and Dart (via `openapi_generator` package) can come in Phase 2 when actual API endpoints exist.

---

## 3. Rust Workspace

### 7 Crates (D-02)

| Crate | Purpose | Phase 1 Contents |
|-------|---------|------------------|
| `saju-common` | Shared types, errors, config | Error types, config struct (from env), DB pool type alias, common models (UserId, DateTime wrappers) |
| `saju-api` | HTTP handlers, routing (axum) | Health check endpoint (`GET /health`), axum Router scaffold, tower middleware setup (CORS, tracing, request ID) |
| `saju-engine` | Saju calculation + AI orchestration | Empty module structure: `calendar/`, `pillars/`, `analysis/`, `prompts/`, `ai/`. No logic yet. |
| `saju-user` | User management | Empty struct + trait scaffold for user repository |
| `saju-subscription` | Subscription + quota management | Empty struct + trait scaffold for subscription repository |
| `saju-ab` | A/B testing framework | Empty struct scaffold |
| `saju-image` | Nano banana image client | Empty struct scaffold |

### Cargo.toml Workspace Configuration

Key decisions for the workspace manifest:
- **Workspace-level dependency management**: Use `[workspace.dependencies]` to pin versions once, reference in each crate with `workspace = true`.
- **Shared features**: Common features like `sqlx` runtime selection (`runtime-tokio`, `tls-rustls`) defined at workspace level.
- **Binary target**: `saju-api` is the only binary crate (others are library crates).

### Dependencies to Include in Phase 1

From STACK.md, the following are needed for the scaffold:

```toml
# Workspace-level [workspace.dependencies]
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

# Date/time
chrono = { version = "0.4", features = ["serde"] }
chrono-tz = "0.10"

# Observability
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }

# Redis
redis = { version = "1.0", features = ["tokio-comp", "connection-manager"] }

# Utilities
uuid = { version = "1", features = ["v4", "serde"] }
thiserror = "2"
anyhow = "1"
dotenvy = "0.15"
```

**Note**: Auth-related crates (`argon2`, `jsonwebtoken`) can be added in Phase 2. AI-related crates (`reqwest`) can be added in Phase 5. Keep Phase 1 dependencies minimal.

### Planning Considerations
- **Compilation time**: 7 crates with full dependency tree will be slow on first build. CI must use `rust-cache` action and `cargo-chef` for Docker layer caching.
- **sqlx compile-time checking**: Requires a running PostgreSQL instance during `cargo build` if using `sqlx::query!` macros. For Phase 1, use `sqlx::query_as` with string queries or set up `DATABASE_URL` in CI. Alternatively, use `sqlx prepare` to generate offline query metadata.
- **Minimum Rust version**: 1.85+ stable (per STACK.md).

---

## 4. TypeScript Gateway

### Stack (D-03)
- **Hono 4.x** -- ultralight (7.6KB), TS-first, Web Standards
- **Zod 3.24.x** -- runtime validation + type inference
- **@hono/zod-validator** -- Hono + Zod middleware integration
- **ioredis 5.x** -- Redis client for rate limiting, session lookup
- **pino 9.x** -- structured JSON logging
- **jose 6.x** -- JWT verification (used in Phase 2, declared in Phase 1)

### Phase 1 Contents
- `tsconfig.json` with strict mode
- ESLint + Prettier config (D-07)
- Health check route (`GET /health`)
- Proxy scaffold to Rust backend (no actual proxying yet, just structure)
- Error handling middleware
- Request logging middleware (pino)
- Build script (`npm run build` produces dist/)
- Dev script (`npm run dev` with hot reload via `tsx watch`)
- Vitest configuration for unit tests

### Runtime Decision
Hono supports Node.js, Bun, Deno, Cloudflare Workers. For local dev and Fly.io deployment:
- **Node.js 20+** with `@hono/node-server` is the safest choice for Fly.io compatibility.
- Bun is an option for faster startup but less mature in production deployments on Fly.io.

### Planning Considerations
- **Gateway-to-backend communication**: For Phase 1, just set up the proxy infrastructure (URL configuration, HTTP client). Actual routes come in Phase 2+.
- **Environment configuration**: Use `.env` files with `dotenv` for local dev. Gateway needs `RUST_BACKEND_URL`, `REDIS_URL`, `JWT_SECRET` (Phase 2) environment variables.

---

## 5. Flutter App

### Stack (D-04)
- **Flutter 3.32+ / Dart 3.8+**
- **flutter_riverpod 3.x** + riverpod_annotation + riverpod_generator
- **go_router 14.x** -- declarative routing
- **lottie 3.x** -- animation rendering (dependency declared, not used yet)

### Phase 1 Contents
- Flutter project scaffold via `flutter create`
- `pubspec.yaml` with all Phase 1 dependency declarations
- Core directory structure: `lib/core/`, `lib/features/`, `lib/shared/`, `lib/data/`
- Theme configuration (colors, typography, spacing constants)
- `go_router` configuration with placeholder routes
- Riverpod setup (`ProviderScope` in main.dart)
- `build_runner` configuration for code generation
- `analysis_options.yaml` with strict dart analyze rules (D-07)
- Basic app shell (MaterialApp.router with theme)

### Dependencies to Declare (not all used in Phase 1)
From STACK.md pubspec.yaml section -- declare all dependencies now so `flutter pub get` works and the dependency tree is locked. Feature-specific usage comes in later phases.

### Planning Considerations
- **Code generation pipeline**: `riverpod_generator`, `freezed`, `json_serializable` all need `build_runner`. Set up the generation command (`dart run build_runner build`) and verify it runs clean even with no generated code yet.
- **Flutter version pinning**: Use `.flutter-version` or `fvm` (Flutter Version Management) to ensure CI and all developers use the same Flutter version.
- **Platform targets**: Both iOS and Android. Verify `flutter build ios` and `flutter build apk` succeed with the dependency set. iOS requires Xcode, so CI needs macOS runners for iOS builds.

---

## 6. PostgreSQL Schema

### Tables (D-09, D-10)

#### `users`
```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    provider VARCHAR(20) NOT NULL,          -- 'kakao', 'naver', 'apple'
    provider_id VARCHAR(255) NOT NULL,
    email VARCHAR(255),
    nickname VARCHAR(100),
    birth_date DATE,                        -- solar date
    birth_time TIME,                        -- nullable (many users don't know)
    birth_type VARCHAR(10) DEFAULT 'solar', -- 'solar' or 'lunar'
    is_leap_month BOOLEAN DEFAULT FALSE,    -- lunar leap month flag
    gender VARCHAR(10),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(provider, provider_id)
);
```

#### `saju_profiles`
```sql
CREATE TABLE saju_profiles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    -- Four pillars stored as structured JSONB (D-09)
    pillars JSONB NOT NULL,                 -- {year: {stem, branch}, month: {...}, day: {...}, hour: {...}}
    five_elements JSONB NOT NULL,           -- {wood: n, fire: n, earth: n, metal: n, water: n}
    ten_gods JSONB NOT NULL,                -- ten gods relationships
    -- Core interpretation (generated once, reused for consistency)
    base_interpretation TEXT,               -- AI-generated base personality reading
    interpretation_version VARCHAR(50),     -- prompt version used
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id)
);
```

#### `readings`
```sql
CREATE TABLE readings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    reading_type VARCHAR(30) NOT NULL,      -- 'basic', 'compatibility', 'daily', 'monthly', 'consultation'
    target_date DATE,                       -- for daily/monthly fortunes
    partner_profile_id UUID,                -- for compatibility readings
    saju_data JSONB NOT NULL,               -- computed saju input data
    prompt_version VARCHAR(50) NOT NULL,    -- tracks which prompt variant was used
    ai_response TEXT NOT NULL,              -- AI-generated interpretation
    variant_id VARCHAR(50),                 -- A/B test variant
    image_url VARCHAR(500),                 -- generated webcomic image URL
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

#### `subscriptions`
```sql
CREATE TABLE subscriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    tier VARCHAR(20) NOT NULL,              -- 'free', 'per_reading', 'standard', 'premium'
    store VARCHAR(20) NOT NULL,             -- 'apple', 'google'
    store_transaction_id VARCHAR(255),
    status VARCHAR(20) NOT NULL DEFAULT 'active', -- 'active', 'expired', 'cancelled', 'grace_period'
    current_period_start TIMESTAMPTZ,
    current_period_end TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

#### `usage_quotas`
```sql
CREATE TABLE usage_quotas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    feature VARCHAR(30) NOT NULL,           -- 'daily_fortune', 'monthly_fortune', 'compatibility', 'consultation'
    period_type VARCHAR(10) NOT NULL,       -- 'daily', 'monthly'
    period_start DATE NOT NULL,
    usage_count INTEGER NOT NULL DEFAULT 0,
    quota_limit INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, feature, period_type, period_start)
);
```

#### `ab_experiments`
```sql
CREATE TABLE ab_experiments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    description TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'draft', -- 'draft', 'active', 'completed'
    variants JSONB NOT NULL,                -- [{id, prompt_version, weight}]
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE ab_assignments (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    experiment_id UUID NOT NULL REFERENCES ab_experiments(id) ON DELETE CASCADE,
    variant_id VARCHAR(50) NOT NULL,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY(user_id, experiment_id)
);

CREATE TABLE expert_reviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    reading_id UUID NOT NULL REFERENCES readings(id) ON DELETE CASCADE,
    reviewer_id UUID NOT NULL,              -- admin/expert user
    theory_score SMALLINT NOT NULL CHECK (theory_score BETWEEN 1 AND 5),
    naturalness_score SMALLINT NOT NULL CHECK (naturalness_score BETWEEN 1 AND 5),
    practicality_score SMALLINT NOT NULL CHECK (practicality_score BETWEEN 1 AND 5),
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

### Migration Strategy (D-10)
- Use `sqlx migrate` for all migrations
- Migration files: `services/backend/migrations/YYYYMMDDHHMMSS_description.sql`
- Each migration is a single `.sql` file (up only -- sqlx doesn't support down migrations natively; reversibility handled by writing compensating migrations)
- Phase 1 creates all tables. Later phases add columns/indexes as needed.

### Planning Considerations
- **JSONB vs normalized columns** (D-09): The `pillars`, `five_elements`, `ten_gods` fields use JSONB because saju data structures are complex and may evolve as new analysis features are added. The trade-off is that JSONB queries require GIN indexes and are slightly slower than direct column access, but the flexibility is worth it for this domain.
- **Index strategy**: Defer GIN indexes on JSONB columns until query patterns are established (Phase 3+). Phase 1 creates only basic indexes: primary keys, foreign keys, unique constraints, and a composite index on `readings(user_id, reading_type, created_at)` for timeline queries.
- **PII encryption**: Birth date/time is sensitive PII under Korean PIPA. The PITFALLS research recommends AES-256 encryption at rest. Decision: implement application-level encryption in Phase 2 (auth phase) rather than Phase 1, but design the schema to accommodate it (VARCHAR for encrypted birth fields if needed).
- **Supabase compatibility** (D-12): Supabase provides managed PostgreSQL. The schema must be compatible with Supabase's PostgreSQL 15+/16+ and their extensions policy. `gen_random_uuid()` requires `pgcrypto` or PostgreSQL 13+ (built-in).

---

## 7. Redis Configuration

### Use Cases (D-11)
| Use Case | Key Pattern | TTL | Data Type |
|----------|-------------|-----|-----------|
| Session cache | `session:{user_id}` | 24h (sliding) | Hash (user_id, tier, token metadata) |
| Usage counter | `quota:{user_id}:{feature}:{period}` | Until period end | Integer (atomic INCR) |
| Fortune cache | `fortune:{saju_hash}:{date}` | 24h | String (JSON) |
| Rate limiting | `ratelimit:{user_id}:{endpoint}` | 1min sliding window | Sorted set |

### Phase 1 Setup
- Redis 7+ in Docker Compose
- Connection configuration in both TS gateway and Rust backend
- Basic connectivity test (ping/pong) as part of health check
- No actual data written yet (usage starts in Phase 2+)

### Planning Considerations
- **Separate logical databases**: Use Redis DB 0 for gateway (rate limiting, session), DB 1 for backend (fortune cache, usage counters). Prevents key collision.
- **Redis persistence**: For local dev, `appendonly yes` is sufficient. For production (Redis Cloud / ElastiCache), managed persistence.
- **Connection pooling**: Rust `redis` crate with `connection-manager` feature provides a managed connection pool. TS `ioredis` handles pooling natively.

---

## 8. Docker Compose

### Services
```yaml
services:
  postgres:
    image: postgres:16-alpine
    ports: ["5432:5432"]
    environment:
      POSTGRES_DB: saju
      POSTGRES_USER: saju
      POSTGRES_PASSWORD: saju_dev
    volumes:
      - postgres_data:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U saju"]

  redis:
    image: redis:7-alpine
    ports: ["6379:6379"]
    command: redis-server --appendonly yes
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]

  backend:
    build:
      context: ./services/backend
      dockerfile: ../../infra/docker/Dockerfile.backend
    ports: ["8080:8080"]
    environment:
      DATABASE_URL: postgres://saju:saju_dev@postgres:5432/saju
      REDIS_URL: redis://redis:6379/1
      RUST_LOG: info
    depends_on:
      postgres: { condition: service_healthy }
      redis: { condition: service_healthy }

  gateway:
    build:
      context: ./services/gateway
      dockerfile: ../../infra/docker/Dockerfile.gateway
    ports: ["3000:3000"]
    environment:
      RUST_BACKEND_URL: http://backend:8080
      REDIS_URL: redis://redis:6379/0
      NODE_ENV: development
    depends_on:
      backend: { condition: service_started }
      redis: { condition: service_healthy }
```

### Dockerfiles

**Rust Backend** (`infra/docker/Dockerfile.backend`):
- Multi-stage build with `cargo-chef` for dependency caching
- Stage 1: `cargo chef prepare` (generate recipe)
- Stage 2: `cargo chef cook` (build dependencies only -- cached layer)
- Stage 3: `cargo build --release` (build app with cached deps)
- Stage 4: Runtime image (debian-slim or alpine with musl) -- final image < 20MB
- The sqlx offline mode (`sqlx prepare`) avoids needing a DB during Docker build

**TS Gateway** (`infra/docker/Dockerfile.gateway`):
- Multi-stage: `node:20-alpine` for build, `node:20-alpine` for runtime
- `npm ci` for deterministic installs
- `npm run build` to compile TypeScript
- Copy only `dist/`, `node_modules/`, `package.json` to runtime stage

### Planning Considerations
- **Flutter is NOT in Docker Compose**: Flutter builds are done on the host machine or CI, not in a container. The mobile app connects to `localhost:3000` (gateway) during development.
- **Database migrations on startup**: The Rust backend should run `sqlx migrate run` on startup or as a separate init container. For Docker Compose, a startup script or entrypoint that runs migrations before starting the server is simplest.
- **Hot reload**: For local dev, prefer running Rust (`cargo watch`) and TS (`tsx watch`) on the host, connecting to Dockerized Postgres/Redis. Full Docker Compose is for integration testing and CI.
- **Volume for Postgres data**: Persist across `docker-compose down` / `up` cycles.

---

## 9. CI Pipeline (GitHub Actions)

### Workflow Structure (D-14)
```yaml
# .github/workflows/ci.yml -- runs on every PR and push to develop/main

jobs:
  rust:
    runs-on: ubuntu-latest
    services:
      postgres:
        image: postgres:16
        env: { POSTGRES_DB: saju_test, POSTGRES_USER: test, POSTGRES_PASSWORD: test }
        ports: ["5432:5432"]
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2          # 60%+ build time savings
      - run: cargo clippy --all-targets -- -D warnings   # D-07
      - run: cargo test --workspace
      - run: cargo build --release

  typescript:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with: { node-version: '20', cache: 'npm', cache-dependency-path: services/gateway/package-lock.json }
      - run: cd services/gateway && npm ci
      - run: cd services/gateway && npx eslint .         # D-07
      - run: cd services/gateway && npx prettier --check .
      - run: cd services/gateway && npx tsc --noEmit     # typecheck
      - run: cd services/gateway && npm test              # Vitest

  flutter:
    runs-on: ubuntu-latest                     # macOS for iOS build verification
    steps:
      - uses: actions/checkout@v4
      - uses: subosito/flutter-action@v2
        with: { flutter-version: '3.32.x', cache: true }
      - run: cd apps/mobile && flutter pub get
      - run: cd apps/mobile && dart analyze --fatal-infos  # D-07
      - run: cd apps/mobile && flutter test
      - run: cd apps/mobile && flutter build apk --debug   # verify builds
```

### Planning Considerations
- **Three parallel jobs**: Rust, TypeScript, Flutter run independently for faster CI.
- **iOS build verification**: Requires macOS runner (more expensive). Consider running iOS build check only on `develop` merges, not every PR. Android `flutter build apk --debug` verifies the Flutter project on Ubuntu.
- **sqlx offline mode for CI**: To avoid needing a real DB for Rust compilation with `query!` macros, use `sqlx prepare` to generate `.sqlx/` metadata and check it into the repo. CI can then build without a DB. Alternatively, use the Postgres service container.
- **Pre-commit hooks** (D-07): Use `pre-commit` framework or `husky` (for TS) + `cargo-husky` (for Rust) to run lint/format checks locally before push.
- **Cache strategy**: `rust-cache` for Cargo, `actions/cache` for npm/Flutter pub. Saves 5-10 minutes per CI run.

---

## 10. Quality Tooling Setup

### Linting & Formatting (D-07)

| Language | Lint | Format | Config File |
|----------|------|--------|-------------|
| Rust | `cargo clippy -- -D warnings` | `cargo fmt` | `rustfmt.toml` (optional) |
| TypeScript | ESLint (flat config) | Prettier | `eslint.config.js`, `.prettierrc` |
| Flutter/Dart | `dart analyze --fatal-infos` | `dart format` | `analysis_options.yaml` |

### Pre-commit Hook Configuration
```yaml
# .pre-commit-config.yaml
repos:
  - repo: local
    hooks:
      - id: rust-fmt
        name: Rust format
        entry: cargo fmt --check
        language: system
        types: [rust]
      - id: rust-clippy
        name: Rust clippy
        entry: cargo clippy -- -D warnings
        language: system
        types: [rust]
      - id: ts-lint
        name: TypeScript lint
        entry: bash -c 'cd services/gateway && npx eslint .'
        language: system
        files: 'services/gateway/.*\.(ts|js)$'
      - id: dart-analyze
        name: Dart analyze
        entry: bash -c 'cd apps/mobile && dart analyze --fatal-infos'
        language: system
        files: 'apps/mobile/.*\.dart$'
```

---

## 11. Key Technical Decisions to Finalize During Planning

### Must Decide Before Implementation

| Decision | Options | Recommendation | Rationale |
|----------|---------|----------------|-----------|
| **Rust binary architecture** | Single binary (saju-api) vs multiple binaries | Single binary | At launch scale (0-10K users), a single binary is simpler to deploy. Crate separation provides code boundary without deployment complexity. |
| **sqlx query mode** | Compile-time checked (`query!`) vs runtime (`query_as`) | Compile-time checked with offline mode | Type safety is worth the setup cost. Use `sqlx prepare` to generate offline metadata. |
| **Gateway runtime** | Node.js vs Bun | Node.js 20+ | More mature on Fly.io, better debugging tools, wider library compatibility. |
| **Rust Docker target** | `musl` (static) vs `glibc` (dynamic) | `musl` with `x86_64-unknown-linux-musl` | Smaller final image, no runtime dependencies. Slight perf overhead negligible for I/O-bound workload. |
| **Migration runner** | App startup vs separate step | App startup with `sqlx migrate run` | Simpler for single-binary deployment. Revisit if deploying multiple replicas (leader election needed). |
| **Flutter feature structure** | Feature-first vs layer-first | Feature-first (`lib/features/<name>/`) | Aligns with ARCHITECTURE.md recommendation. Each feature is self-contained. |
| **Shared types approach** | OpenAPI codegen now vs later | Later (Phase 2+) | No API endpoints exist yet. Declare OpenAPI as the approach (D-05), generate code when endpoints exist. |

### Can Defer to Implementation

- PostgreSQL index strategy beyond PKs/FKs (decide when query patterns emerge)
- PgBouncer configuration (not needed until horizontal scaling)
- Kubernetes manifests (production is Docker Compose until scale demands K8s)
- Grafana/Sentry integration details (monitoring setup deferred to when there's something to monitor)

---

## 12. Risk Factors for This Phase

| Risk | Likelihood | Impact | Mitigation |
|------|-----------|--------|------------|
| **Rust compile times slow CI** | HIGH | MEDIUM | Use `rust-cache` action, `cargo-chef` for Docker, workspace dependency deduplication |
| **sqlx compile-time checking setup complexity** | MEDIUM | LOW | Use offline mode (`sqlx prepare`), document the workflow clearly |
| **Flutter dependency conflicts** | LOW | MEDIUM | Pin all versions in pubspec.yaml, run `flutter pub get` early to detect conflicts |
| **Docker Compose networking issues** | LOW | LOW | Use `depends_on` with health checks, named networks |
| **Schema design needs revision later** | MEDIUM | LOW | JSONB fields (D-09) provide flexibility; migrations allow incremental changes |
| **CI macOS runner cost for Flutter iOS builds** | MEDIUM | LOW | Run iOS build check only on develop/main, not every PR |

---

## 13. Pitfalls Relevant to Phase 1

From PITFALLS.md, these pitfalls have Phase 1 implications:

1. **Pitfall 9 (Rust complexity slowing iteration)**: The crate boundary must be clear. saju-engine owns calculation, saju-api owns HTTP, gateway owns cross-cutting concerns. If the boundary is wrong, every feature touches two codebases. Mitigation: define clear crate responsibilities in Phase 1, keep scaffolds minimal.

2. **Pitfall 7 (Contradictory readings)**: The `saju_profiles` table design must support "generate once, reuse everywhere" pattern. The schema includes `base_interpretation` and `interpretation_version` fields for this reason. This architectural decision is baked into Phase 1 schema.

3. **Pitfall 2 (Manseryeok errors)**: The `saju_profiles.pillars` JSONB structure must be designed to hold all four pillars with full 천간/지지/오행 data. The schema must be extensible for 신살, 지장간, and advanced concepts added in Phase 3+.

4. **Pitfall 10 (Missing saju edge cases)**: The saju-engine crate scaffold should pre-create module directories (`calendar/`, `pillars/`, `analysis/`) that signal the intended architecture -- even though they're empty in Phase 1.

---

## 14. Success Verification Checklist

After Phase 1 implementation, verify:

- [ ] `cargo build --workspace` succeeds with zero warnings (clippy clean)
- [ ] `cargo test --workspace` passes (health check test at minimum)
- [ ] `cd services/gateway && npm run build` produces `dist/`
- [ ] `cd services/gateway && npm test` passes (health check test at minimum)
- [ ] `cd apps/mobile && flutter build apk --debug` succeeds
- [ ] `cd apps/mobile && flutter test` passes (widget test at minimum)
- [ ] `docker-compose up` starts postgres, redis, backend, gateway
- [ ] `curl http://localhost:8080/health` returns 200 (Rust backend)
- [ ] `curl http://localhost:3000/health` returns 200 (TS gateway)
- [ ] Database migrations run: all 6+ tables created with correct schema
- [ ] Redis connectivity: both gateway and backend can ping Redis
- [ ] CI pipeline: all three jobs (rust, typescript, flutter) pass on GitHub Actions
- [ ] Pre-commit hooks: `cargo fmt`, `clippy`, `eslint`, `dart analyze` all run
- [ ] Git Flow: `main` and `develop` branches exist

---

## 15. Estimated Complexity

| Plan | Complexity | Estimated Effort | Dependencies |
|------|-----------|------------------|--------------|
| 1. Monorepo structure | Low | 1-2 hours | None |
| 2. Rust workspace | Medium | 4-6 hours | Plan 1 |
| 3. TS gateway scaffold | Low-Medium | 2-3 hours | Plan 1 |
| 4. Flutter scaffold | Medium | 3-4 hours | Plan 1 |
| 5. PostgreSQL schema | Medium-High | 4-6 hours | Plan 1, Plan 2 (for sqlx) |
| 6. Redis configuration | Low | 1-2 hours | Plan 1 |
| 7. Docker Compose | Medium | 3-4 hours | Plans 2, 3, 5, 6 |
| 8. CI pipeline | Medium | 3-4 hours | Plans 2, 3, 4 |

**Total estimated effort**: 21-31 hours
**Parallelizable**: Plans 2, 3, 4 can proceed in parallel after Plan 1. Plan 7 requires 2, 3, 5, 6. Plan 8 requires 2, 3, 4.

**Recommended execution order**: 1 -> (2, 3, 4 in parallel) -> 5 -> 6 -> 7 -> 8

---

*Research completed: 2026-03-26*
*Phase: 01-project-infrastructure-database*
