---
phase: 02-authentication-user-management
plan: 01
subsystem: auth
tags: [rust, sqlx, jwt, rs256, axum, jsonwebtoken, user-crud]

# Dependency graph
requires:
  - phase: 01-project-infrastructure-database
    provides: Rust workspace, saju-common crate, saju-user scaffold, saju-api scaffold, PostgreSQL users table migration
provides:
  - UserRepository with CRUD operations (find_by_provider, create, find_or_create, find_by_id, update_profile, delete)
  - JwtService with RS256 access token (15min) and refresh token (30 day) generation
  - Internal API endpoints (POST /internal/users/find-or-create, GET /internal/users/:id, PUT /internal/users/:id/profile)
  - AppError IntoResponse with JSON error bodies and HTTP status codes
  - AppConfig extended with jwt_private_key, jwt_public_key, internal_api_key
affects: [02-02-ts-gateway-auth, 02-03-social-login, 02-04-token-refresh, 02-05-flutter-auth]

# Tech tracking
tech-stack:
  added: [jsonwebtoken 9.x]
  patterns: [X-Internal-Key header validation, AppState with Arc<JwtService>, UserRepository wrapping PgPool]

key-files:
  created:
    - services/backend/crates/saju-user/src/models.rs
    - services/backend/crates/saju-user/src/jwt.rs
    - services/backend/crates/saju-api/src/routes/mod.rs
    - services/backend/crates/saju-api/src/routes/internal_users.rs
  modified:
    - services/backend/Cargo.toml
    - services/backend/crates/saju-user/Cargo.toml
    - services/backend/crates/saju-api/Cargo.toml
    - services/backend/crates/saju-common/Cargo.toml
    - services/backend/crates/saju-common/src/config.rs
    - services/backend/crates/saju-common/src/error.rs
    - services/backend/crates/saju-user/src/lib.rs
    - services/backend/crates/saju-user/src/repository.rs
    - services/backend/crates/saju-api/src/main.rs

key-decisions:
  - "Added axum dependency to saju-common for IntoResponse trait implementation"
  - "UserRepository is Clone (wraps PgPool which is Clone) for axum State extraction"
  - "Internal API key validation via per-handler function rather than middleware layer"
  - "Used axum 0.8 path syntax {id} instead of :id for route parameters"

patterns-established:
  - "Internal API protection: X-Internal-Key header validation pattern"
  - "AppState struct: UserRepository + Arc<JwtService> + AppConfig"
  - "AppError -> IntoResponse with JSON { error, message } body"

requirements-completed: [AUTH-01, AUTH-02]

# Metrics
duration: 4min
completed: 2026-03-26
---

# Phase 02 Plan 01: Rust User Service Summary

**RS256 JWT generation with 15min/30day token TTLs, UserRepository CRUD via sqlx, and internal API endpoints protected by X-Internal-Key header**

## Performance

- **Duration:** 4 min
- **Started:** 2026-03-26T13:00:58Z
- **Completed:** 2026-03-26T13:05:32Z
- **Tasks:** 6
- **Files modified:** 13

## Accomplishments
- User model mapped to PostgreSQL users table with sqlx::FromRow
- UserRepository with 6 async CRUD operations (find_by_provider, create, find_or_create, find_by_id, update_profile, delete)
- JwtService generating RS256 access tokens (15 min) and refresh tokens (30 day) with proper claims
- Internal API endpoints mounted at /internal/users/* with X-Internal-Key protection
- AppError with IntoResponse implementing proper HTTP status code mapping
- Clean compilation with SQLX_OFFLINE=true across entire workspace

## Task Commits

Each task was committed atomically:

1. **Task 01.1: Add workspace dependencies** - `822386e` (chore)
2. **Task 01.2: Extend AppConfig and AppError** - `7a6385d` (feat)
3. **Task 01.3: Create User model and domain types** - `c35aa93` (feat)
4. **Task 01.4: Implement UserRepository** - `8b33e7b` (feat)
5. **Task 01.5: Implement RS256 JWT generation** - `e94774d` (feat)
6. **Task 01.6: Create internal user API routes** - `e88ca17` (feat)

## Files Created/Modified
- `services/backend/Cargo.toml` - Added jsonwebtoken workspace dependency
- `services/backend/crates/saju-user/Cargo.toml` - Added serde_json, chrono, jsonwebtoken, thiserror deps
- `services/backend/crates/saju-api/Cargo.toml` - Added saju-user, sqlx, uuid deps
- `services/backend/crates/saju-common/Cargo.toml` - Added axum dependency for IntoResponse
- `services/backend/crates/saju-common/src/config.rs` - JWT keys and internal API key fields
- `services/backend/crates/saju-common/src/error.rs` - Unauthorized/Conflict variants + IntoResponse
- `services/backend/crates/saju-user/src/lib.rs` - Export jwt, models, repository modules
- `services/backend/crates/saju-user/src/models.rs` - User, Provider, CreateUserInput, UpdateProfileInput, FindOrCreateResult
- `services/backend/crates/saju-user/src/repository.rs` - UserRepository with 6 CRUD methods
- `services/backend/crates/saju-user/src/jwt.rs` - JwtService with RS256 token generation/verification
- `services/backend/crates/saju-api/src/main.rs` - AppState, PgPool init, route mounting
- `services/backend/crates/saju-api/src/routes/mod.rs` - Route module declarations
- `services/backend/crates/saju-api/src/routes/internal_users.rs` - 3 internal endpoints with auth

## Decisions Made
- Added axum as dependency to saju-common crate (was not in plan) to implement IntoResponse for AppError - the plan required IntoResponse but saju-common lacked axum
- Made UserRepository Clone (wrapping PgPool which is Clone) to satisfy axum State requirements
- Used per-handler function for X-Internal-Key validation instead of axum middleware layer for simplicity
- Used axum 0.8 path parameter syntax `{id}` instead of legacy `:id` syntax

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] Added axum dependency to saju-common**
- **Found during:** Task 01.2 (Extend AppConfig and AppError)
- **Issue:** Plan required `impl IntoResponse for AppError` in saju-common, but saju-common did not have axum as a dependency
- **Fix:** Added `axum = { workspace = true }` to saju-common/Cargo.toml
- **Files modified:** services/backend/crates/saju-common/Cargo.toml
- **Verification:** Workspace compiles clean with SQLX_OFFLINE=true
- **Committed in:** 7a6385d (Task 01.2 commit)

**2. [Rule 1 - Bug] Removed unused StatusCode import**
- **Found during:** Task 01.6 (Create internal user API routes)
- **Issue:** StatusCode was imported but not directly used (used indirectly through AppError::IntoResponse)
- **Fix:** Removed unused import to eliminate compiler warning
- **Files modified:** services/backend/crates/saju-api/src/routes/internal_users.rs
- **Verification:** Clean compilation with no warnings
- **Committed in:** e88ca17 (Task 01.6 commit)

---

**Total deviations:** 2 auto-fixed (1 blocking, 1 bug)
**Impact on plan:** Both auto-fixes necessary for clean compilation. No scope creep.

## Issues Encountered
None - all tasks executed smoothly.

## User Setup Required
None - no external service configuration required.

## Next Phase Readiness
- Rust backend user service is complete and ready for TS Gateway auth layer (Plan 02)
- Internal endpoints available for gateway to proxy social login flows
- JWT generation ready for token issuance in auth flow
- Note: Requires running PostgreSQL with users table migration applied for runtime

## Self-Check: PASSED

All 4 created files verified present. All 6 task commits verified in git log. SQLX_OFFLINE=true cargo check compiles clean.

---
*Phase: 02-authentication-user-management*
*Completed: 2026-03-26*
