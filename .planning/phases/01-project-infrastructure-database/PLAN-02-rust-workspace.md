# Plan 02: Set Up Rust Workspace with Crates

```yaml
wave: 2
depends_on: ["PLAN-01-monorepo-structure"]
files_modified:
  - services/backend/Cargo.toml
  - services/backend/crates/saju-common/Cargo.toml
  - services/backend/crates/saju-common/src/lib.rs
  - services/backend/crates/saju-api/Cargo.toml
  - services/backend/crates/saju-api/src/main.rs
  - services/backend/crates/saju-engine/Cargo.toml
  - services/backend/crates/saju-engine/src/lib.rs
  - services/backend/crates/saju-user/Cargo.toml
  - services/backend/crates/saju-user/src/lib.rs
  - services/backend/crates/saju-subscription/Cargo.toml
  - services/backend/crates/saju-subscription/src/lib.rs
  - services/backend/crates/saju-ab/Cargo.toml
  - services/backend/crates/saju-ab/src/lib.rs
  - services/backend/crates/saju-image/Cargo.toml
  - services/backend/crates/saju-image/src/lib.rs
  - services/backend/rust-toolchain.toml
autonomous: true
requirements: []
```

## Goal

Create the Rust workspace with 7 crates (D-02), workspace-level dependency management, health check endpoint in saju-api, and skeleton structures for all crates. `cargo build --workspace` must succeed with zero warnings.

## must_haves

- Workspace Cargo.toml at `services/backend/Cargo.toml` with all 7 crate members
- `[workspace.dependencies]` pins dependency versions once at workspace level
- `saju-api` is the only binary crate with a `GET /health` endpoint
- All other crates are library crates with skeleton structures
- `saju-engine` has empty module directories: `calendar/`, `pillars/`, `analysis/`, `prompts/`, `ai/`
- `cargo build --workspace` compiles without errors or warnings
- `cargo clippy --all-targets -- -D warnings` passes clean

## Tasks

<task id="02.1">
<title>Create workspace Cargo.toml with workspace-level dependencies</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 3: Rust Workspace)
- /Users/ahnchul0/Downloads/saju/.planning/research/STACK.md (Rust Backend Stack section for versions)
</read_first>
<action>
Create `services/backend/Cargo.toml`:

```toml
[workspace]
members = [
    "crates/saju-common",
    "crates/saju-api",
    "crates/saju-engine",
    "crates/saju-user",
    "crates/saju-subscription",
    "crates/saju-ab",
    "crates/saju-image",
]
resolver = "2"

[workspace.dependencies]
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

# Internal crates
saju-common = { path = "crates/saju-common" }
saju-engine = { path = "crates/saju-engine" }
saju-user = { path = "crates/saju-user" }
saju-subscription = { path = "crates/saju-subscription" }
saju-ab = { path = "crates/saju-ab" }
saju-image = { path = "crates/saju-image" }
```
</action>
<acceptance_criteria>
- `test -f services/backend/Cargo.toml && echo "exists"` outputs "exists"
- `grep '\[workspace\]' services/backend/Cargo.toml` finds workspace declaration
- `grep 'saju-common' services/backend/Cargo.toml` finds all 7 crate members
- `grep 'saju-api' services/backend/Cargo.toml` confirms saju-api is a member
- `grep '\[workspace.dependencies\]' services/backend/Cargo.toml` finds shared deps section
- `grep 'axum = "0.8"' services/backend/Cargo.toml` confirms axum version
- `grep 'sqlx' services/backend/Cargo.toml` confirms sqlx dependency
</acceptance_criteria>
</task>

<task id="02.2">
<title>Create rust-toolchain.toml to pin Rust version</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 3, minimum Rust version 1.85+)
</read_first>
<action>
Create `services/backend/rust-toolchain.toml`:

```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
```
</action>
<acceptance_criteria>
- `test -f services/backend/rust-toolchain.toml && echo "exists"` outputs "exists"
- `grep 'channel = "stable"' services/backend/rust-toolchain.toml` confirms stable channel
- `grep "clippy" services/backend/rust-toolchain.toml` confirms clippy component
- `grep "rustfmt" services/backend/rust-toolchain.toml` confirms rustfmt component
</acceptance_criteria>
</task>

<task id="02.3">
<title>Create saju-common crate with shared types, errors, config</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 3: saju-common purpose)
</read_first>
<action>
Create `services/backend/crates/saju-common/Cargo.toml`:

```toml
[package]
name = "saju-common"
version = "0.1.0"
edition = "2021"

[dependencies]
chrono = { workspace = true }
chrono-tz = { workspace = true }
redis = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
sqlx = { workspace = true }
thiserror = { workspace = true }
uuid = { workspace = true }
tracing = { workspace = true }
```

Create `services/backend/crates/saju-common/src/lib.rs`:

```rust
pub mod config;
pub mod error;
pub mod types;

pub use config::AppConfig;
pub use error::AppError;
```

Create `services/backend/crates/saju-common/src/config.rs`:

```rust
use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub redis_url: String,
    pub host: String,
    pub port: u16,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, env::VarError> {
        Ok(Self {
            database_url: env::var("DATABASE_URL")?,
            redis_url: env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379/1".to_string()),
            host: env::var("BACKEND_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port: env::var("BACKEND_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .unwrap_or(8080),
        })
    }
}
```

Create `services/backend/crates/saju-common/src/error.rs`:

```rust
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Internal error: {0}")]
    Internal(String),
}
```

Create `services/backend/crates/saju-common/src/types.rs`:

```rust
use chrono::{NaiveDate, NaiveTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Strongly-typed user ID wrapper
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, sqlx::Type)]
#[sqlx(transparent)]
pub struct UserId(pub Uuid);

impl UserId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for UserId {
    fn default() -> Self {
        Self::new()
    }
}

/// Birth date type for 사주 calculations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CalendarType {
    Solar,
    Lunar { is_leap_month: bool },
}

/// Birth datetime input for 사주 calculation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BirthDateTime {
    pub date: NaiveDate,
    pub time: Option<NaiveTime>,
    pub calendar_type: CalendarType,
}
```
</action>
<acceptance_criteria>
- `test -f services/backend/crates/saju-common/Cargo.toml && echo "exists"` outputs "exists"
- `grep 'name = "saju-common"' services/backend/crates/saju-common/Cargo.toml` confirms crate name
- `test -f services/backend/crates/saju-common/src/lib.rs && echo "exists"` outputs "exists"
- `grep "pub mod config" services/backend/crates/saju-common/src/lib.rs` finds config module
- `grep "pub mod error" services/backend/crates/saju-common/src/lib.rs` finds error module
- `grep "pub mod types" services/backend/crates/saju-common/src/lib.rs` finds types module
- `test -f services/backend/crates/saju-common/src/config.rs` confirms config file exists
- `test -f services/backend/crates/saju-common/src/error.rs` confirms error file exists
- `test -f services/backend/crates/saju-common/src/types.rs` confirms types file exists
- `grep "AppConfig" services/backend/crates/saju-common/src/config.rs` confirms config struct
- `grep "AppError" services/backend/crates/saju-common/src/error.rs` confirms error enum
- `grep "UserId" services/backend/crates/saju-common/src/types.rs` confirms UserId type
- `grep "BirthDateTime" services/backend/crates/saju-common/src/types.rs` confirms BirthDateTime type
</acceptance_criteria>
</task>

<task id="02.4">
<title>Create saju-api binary crate with health check endpoint</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 3: saju-api purpose)
</read_first>
<action>
Create `services/backend/crates/saju-api/Cargo.toml`:

```toml
[package]
name = "saju-api"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "saju-api"
path = "src/main.rs"

[dependencies]
saju-common = { workspace = true }
axum = { workspace = true }
tokio = { workspace = true }
tower = { workspace = true }
tower-http = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }
dotenvy = { workspace = true }
```

Create `services/backend/crates/saju-api/src/main.rs`:

```rust
use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod health;

#[tokio::main]
async fn main() {
    // Load .env file if present
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "saju_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .route("/health", get(health::health_check))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive());

    let host = std::env::var("BACKEND_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = std::env::var("BACKEND_PORT").unwrap_or_else(|_| "8080".to_string());
    let addr = format!("{host}:{port}");

    tracing::info!("Starting saju-api server on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

Create `services/backend/crates/saju-api/src/health.rs`:

```rust
use axum::Json;
use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

pub async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}
```
</action>
<acceptance_criteria>
- `test -f services/backend/crates/saju-api/Cargo.toml && echo "exists"` outputs "exists"
- `grep 'name = "saju-api"' services/backend/crates/saju-api/Cargo.toml` confirms crate name
- `grep '[[bin]]' services/backend/crates/saju-api/Cargo.toml` confirms binary target
- `test -f services/backend/crates/saju-api/src/main.rs && echo "exists"` outputs "exists"
- `test -f services/backend/crates/saju-api/src/health.rs && echo "exists"` outputs "exists"
- `grep "health_check" services/backend/crates/saju-api/src/health.rs` confirms handler exists
- `grep '"/health"' services/backend/crates/saju-api/src/main.rs` confirms health route
- `grep "HealthResponse" services/backend/crates/saju-api/src/health.rs` confirms response struct
</acceptance_criteria>
</task>

<task id="02.5">
<title>Create saju-engine library crate with module scaffolding</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 3: saju-engine purpose)
- /Users/ahnchul0/Downloads/saju/.planning/research/ARCHITECTURE.md (saju-engine module structure)
</read_first>
<action>
Create `services/backend/crates/saju-engine/Cargo.toml`:

```toml
[package]
name = "saju-engine"
version = "0.1.0"
edition = "2021"

[dependencies]
saju-common = { workspace = true }
chrono = { workspace = true }
chrono-tz = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
tracing = { workspace = true }
```

Create `services/backend/crates/saju-engine/src/lib.rs`:

```rust
//! 사주 Engine - Deterministic 만세력 calculation and AI orchestration
//!
//! This crate is the computational heart of the saju system.
//! It performs deterministic 사주 calculations and constructs
//! structured prompts for AI interpretation.
//!
//! # Module Structure
//! - `calendar`: 만세력 (ten-thousand-year calendar) lookup and conversion
//! - `pillars`: 사주팔자 (four pillars) computation
//! - `analysis`: 오행/십신/신살 analysis
//! - `prompts`: Claude prompt template system
//! - `ai`: Claude API client and response parsing

pub mod calendar;
pub mod pillars;
pub mod analysis;
pub mod prompts;
pub mod ai;
```

Create the following empty module files:

`services/backend/crates/saju-engine/src/calendar/mod.rs`:
```rust
//! 만세력 calendar module
//! - 음력/양력 conversion (with 윤달 handling)
//! - 절기 (solar term) boundary calculation
//! - Historical timezone handling (KST/JST)
```

`services/backend/crates/saju-engine/src/pillars/mod.rs`:
```rust
//! 사주팔자 (Four Pillars) calculation module
//! - 년주 (Year Pillar)
//! - 월주 (Month Pillar) - based on 절기, not calendar month
//! - 일주 (Day Pillar) - with 야자시 boundary handling
//! - 시주 (Hour Pillar)
```

`services/backend/crates/saju-engine/src/analysis/mod.rs`:
```rust
//! 사주 analysis module
//! - 오행 (Five Elements) balance analysis
//! - 십신 (Ten Gods) relationship analysis
//! - 용신 (Favorable Element) identification
//! - 대운/세운/월운/일운 cycle calculations
```

`services/backend/crates/saju-engine/src/prompts/mod.rs`:
```rust
//! Prompt template system for Claude AI
//! - Composable prompt modules per reading type
//! - 사주 context injection (pillars, 오행, 십신)
//! - Version tracking for A/B testing
```

`services/backend/crates/saju-engine/src/ai/mod.rs`:
```rust
//! Claude AI client and response parsing
//! - HTTP client wrapper for Claude Messages API
//! - Response validation against computed 사주 data
//! - Retry and error handling
```
</action>
<acceptance_criteria>
- `test -f services/backend/crates/saju-engine/Cargo.toml && echo "exists"` outputs "exists"
- `grep 'name = "saju-engine"' services/backend/crates/saju-engine/Cargo.toml` confirms name
- `test -f services/backend/crates/saju-engine/src/lib.rs && echo "exists"` outputs "exists"
- `grep "pub mod calendar" services/backend/crates/saju-engine/src/lib.rs` confirms calendar module
- `grep "pub mod pillars" services/backend/crates/saju-engine/src/lib.rs` confirms pillars module
- `grep "pub mod analysis" services/backend/crates/saju-engine/src/lib.rs` confirms analysis module
- `grep "pub mod prompts" services/backend/crates/saju-engine/src/lib.rs` confirms prompts module
- `grep "pub mod ai" services/backend/crates/saju-engine/src/lib.rs` confirms ai module
- `test -f services/backend/crates/saju-engine/src/calendar/mod.rs` confirms calendar dir
- `test -f services/backend/crates/saju-engine/src/pillars/mod.rs` confirms pillars dir
- `test -f services/backend/crates/saju-engine/src/analysis/mod.rs` confirms analysis dir
- `test -f services/backend/crates/saju-engine/src/prompts/mod.rs` confirms prompts dir
- `test -f services/backend/crates/saju-engine/src/ai/mod.rs` confirms ai dir
</acceptance_criteria>
</task>

<task id="02.6">
<title>Create remaining library crates (saju-user, saju-subscription, saju-ab, saju-image)</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 3: crate purposes)
</read_first>
<action>
Create each crate with minimal Cargo.toml and a skeleton lib.rs.

**saju-user** (`services/backend/crates/saju-user/Cargo.toml`):
```toml
[package]
name = "saju-user"
version = "0.1.0"
edition = "2021"

[dependencies]
saju-common = { workspace = true }
sqlx = { workspace = true }
serde = { workspace = true }
uuid = { workspace = true }
tracing = { workspace = true }
```

`services/backend/crates/saju-user/src/lib.rs`:
```rust
//! User management service
//! - Registration and profile CRUD
//! - Birth datetime storage
//! - Session token generation

pub mod repository;

pub use repository::UserRepository;
```

`services/backend/crates/saju-user/src/repository.rs`:
```rust
/// User repository trait for database operations
pub struct UserRepository;

impl UserRepository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for UserRepository {
    fn default() -> Self {
        Self::new()
    }
}
```

**saju-subscription** (`services/backend/crates/saju-subscription/Cargo.toml`):
```toml
[package]
name = "saju-subscription"
version = "0.1.0"
edition = "2021"

[dependencies]
saju-common = { workspace = true }
sqlx = { workspace = true }
serde = { workspace = true }
uuid = { workspace = true }
tracing = { workspace = true }
```

`services/backend/crates/saju-subscription/src/lib.rs`:
```rust
//! Subscription and quota management service
//! - Tier management (free, per_reading, standard, premium)
//! - Subscription lifecycle (create, renew, cancel, expire)
//! - Usage quota tracking

pub mod repository;

pub use repository::SubscriptionRepository;
```

`services/backend/crates/saju-subscription/src/repository.rs`:
```rust
/// Subscription repository for database operations
pub struct SubscriptionRepository;

impl SubscriptionRepository {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SubscriptionRepository {
    fn default() -> Self {
        Self::new()
    }
}
```

**saju-ab** (`services/backend/crates/saju-ab/Cargo.toml`):
```toml
[package]
name = "saju-ab"
version = "0.1.0"
edition = "2021"

[dependencies]
saju-common = { workspace = true }
serde = { workspace = true }
uuid = { workspace = true }
tracing = { workspace = true }
```

`services/backend/crates/saju-ab/src/lib.rs`:
```rust
//! A/B testing framework
//! - Experiment management
//! - Variant assignment
//! - Expert review data collection
```

**saju-image** (`services/backend/crates/saju-image/Cargo.toml`):
```toml
[package]
name = "saju-image"
version = "0.1.0"
edition = "2021"

[dependencies]
saju-common = { workspace = true }
serde = { workspace = true }
tracing = { workspace = true }
```

`services/backend/crates/saju-image/src/lib.rs`:
```rust
//! Nano banana image generation client
//! - Image generation requests
//! - Async retrieval and storage
```
</action>
<acceptance_criteria>
- `test -f services/backend/crates/saju-user/Cargo.toml` confirms file exists
- `test -f services/backend/crates/saju-user/src/lib.rs` confirms file exists
- `test -f services/backend/crates/saju-user/src/repository.rs` confirms file exists
- `grep "UserRepository" services/backend/crates/saju-user/src/lib.rs` confirms struct
- `test -f services/backend/crates/saju-subscription/Cargo.toml` confirms file exists
- `test -f services/backend/crates/saju-subscription/src/lib.rs` confirms file exists
- `grep "SubscriptionRepository" services/backend/crates/saju-subscription/src/lib.rs` confirms struct
- `test -f services/backend/crates/saju-ab/Cargo.toml` confirms file exists
- `test -f services/backend/crates/saju-ab/src/lib.rs` confirms file exists
- `test -f services/backend/crates/saju-image/Cargo.toml` confirms file exists
- `test -f services/backend/crates/saju-image/src/lib.rs` confirms file exists
</acceptance_criteria>
</task>

<task id="02.7">
<title>Verify Rust workspace builds clean</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/backend/Cargo.toml (verify workspace config)
</read_first>
<action>
From `services/backend/`, run:

```bash
cd services/backend && cargo build --workspace
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

All three commands must exit with code 0. Fix any compilation errors, clippy warnings, or formatting issues before completing this task.
</action>
<acceptance_criteria>
- `cd services/backend && cargo build --workspace` exits with code 0
- `cd services/backend && cargo clippy --all-targets -- -D warnings` exits with code 0
- `cd services/backend && cargo fmt --check` exits with code 0
</acceptance_criteria>
</task>

## Verification

After all tasks complete:
1. `cd services/backend && cargo build --workspace` succeeds with zero errors
2. `cd services/backend && cargo clippy --all-targets -- -D warnings` passes clean
3. All 7 crates exist with proper Cargo.toml files
4. `saju-engine` has 5 module directories (calendar, pillars, analysis, prompts, ai)

---
*Plan: 02-rust-workspace*
*Phase: 01-project-infrastructure-database*
*Wave: 2*
