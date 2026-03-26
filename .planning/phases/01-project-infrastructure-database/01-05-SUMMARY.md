---
phase: 01-project-infrastructure-database
plan: 05
subsystem: database
tags: [postgresql, sqlx, migrations, jsonb, uuid, triggers, saju-schema]

# Dependency graph
requires:
  - phase: 01-project-infrastructure-database
    provides: monorepo structure (Plan 01), Rust workspace with sqlx dependency (Plan 02)
provides:
  - 8 PostgreSQL tables: users, saju_profiles, readings, subscriptions, usage_quotas, ab_experiments, ab_assignments, expert_reviews
  - JSONB columns for flexible saju data (pillars, five_elements, ten_gods, saju_data, variants)
  - updated_at trigger function for automatic timestamp management
  - Complete migration set for sqlx migrate run
affects: [02-authentication, 03-manseryeok-core, 05-ai-integration, 06-subscription-payment, 07-usage-quotas, 10-quality-assurance]

# Tech tracking
tech-stack:
  added: [postgresql-migrations, plpgsql-triggers]
  patterns: [sqlx-migration-naming, uuid-primary-keys, jsonb-flexible-storage, check-constraints, partial-indexes, composite-indexes]

key-files:
  created:
    - services/backend/migrations/20260326000001_create_users.sql
    - services/backend/migrations/20260326000002_create_saju_profiles.sql
    - services/backend/migrations/20260326000003_create_readings.sql
    - services/backend/migrations/20260326000004_create_subscriptions.sql
    - services/backend/migrations/20260326000005_create_usage_quotas.sql
    - services/backend/migrations/20260326000006_create_ab_experiments.sql
    - services/backend/migrations/20260326000007_create_updated_at_trigger.sql
  modified: []

key-decisions:
  - "Used gen_random_uuid() for all PKs instead of application-generated UUIDs"
  - "JSONB for saju data structures to support varying schemas across reading types"
  - "Partial indexes for email lookups, active subscriptions, and A/B variants"
  - "Composite PK on ab_assignments (user_id, experiment_id) for sticky assignment"
  - "Ran verification against PostgreSQL 14 locally (syntax compatible with PG 16)"

patterns-established:
  - "Migration naming: YYYYMMDDHHMMSS_description.sql (sqlx convention)"
  - "All tables use UUID PKs with gen_random_uuid()"
  - "All FKs use ON DELETE CASCADE except partner_profile_id (SET NULL)"
  - "All tables with updated_at get a BEFORE UPDATE trigger"
  - "CHECK constraints for enum-like columns instead of PostgreSQL enums"
  - "Partial indexes for filtered queries (WHERE clause on index)"

requirements-completed: []

# Metrics
duration: 3min
completed: 2026-03-26
---

# Phase 01 Plan 05: PostgreSQL Schema + Migrations Summary

**8 tables with JSONB saju data, 4-tier subscription model, A/B testing schema, and auto-updated_at triggers via sqlx migrations**

## Performance

- **Duration:** 3 min
- **Started:** 2026-03-26T11:45:34Z
- **Completed:** 2026-03-26T11:49:03Z
- **Tasks:** 8
- **Files created:** 7

## Accomplishments
- Created complete PostgreSQL schema covering users, saju profiles, readings, subscriptions, usage quotas, and A/B testing
- JSONB columns for flexible saju data (pillars, five_elements, ten_gods, saju_data, variants) supporting varying reading types
- 12 custom indexes including composite, partial, and filtered indexes for optimized query patterns
- Reusable updated_at trigger function applied to 4 tables
- All migrations verified against running PostgreSQL -- zero errors, all 8 tables created

## Task Commits

Each task was committed atomically:

1. **Task 05.1: Create users table migration** - `8bb5198` (feat)
2. **Task 05.2: Create saju_profiles table migration** - `2003175` (feat)
3. **Task 05.3: Create readings table migration** - `6c0f77d` (feat)
4. **Task 05.4: Create subscriptions table migration** - `404349d` (feat)
5. **Task 05.5: Create usage_quotas table migration** - `5fdf749` (feat)
6. **Task 05.6: Create A/B experiments, assignments, and expert_reviews migration** - `1514ec2` (feat)
7. **Task 05.7: Create updated_at trigger function migration** - `8ad8ef1` (feat)
8. **Task 05.8: Verify migrations run against PostgreSQL** - (verification only, no file changes)

## Files Created/Modified
- `services/backend/migrations/20260326000001_create_users.sql` - Users table with social auth providers, birth data, email index
- `services/backend/migrations/20260326000002_create_saju_profiles.sql` - Saju profiles with JSONB pillars/elements/gods, one-per-user unique
- `services/backend/migrations/20260326000003_create_readings.sql` - Readings with 5 types, composite index, A/B variant tracking
- `services/backend/migrations/20260326000004_create_subscriptions.sql` - 4-tier subscriptions with store tracking, active-status partial index
- `services/backend/migrations/20260326000005_create_usage_quotas.sql` - Usage quotas with unique (user, feature, period_type, period_start)
- `services/backend/migrations/20260326000006_create_ab_experiments.sql` - A/B experiments + assignments (sticky) + expert reviews (1-5 scores)
- `services/backend/migrations/20260326000007_create_updated_at_trigger.sql` - Reusable plpgsql trigger function, 4 BEFORE UPDATE triggers

## Decisions Made
- Used gen_random_uuid() for all primary keys (built-in PostgreSQL, no extension needed)
- JSONB for saju data structures to support varying schemas across reading types without schema changes
- CHECK constraints for enum-like columns (provider, tier, status, reading_type) instead of PostgreSQL ENUMs to allow easier migration
- Partial indexes on filtered conditions (email IS NOT NULL, status = 'active', variant_id IS NOT NULL) for query optimization
- Verified against PostgreSQL 14 locally -- all syntax is PG 14+ compatible and will work identically on PG 16

## Deviations from Plan

None - plan executed exactly as written.

## Issues Encountered
- Docker daemon not running, so used local PostgreSQL 14 (Homebrew) for migration verification instead of Docker PostgreSQL 16. All SQL syntax used is PG 14+ compatible, so this does not affect correctness.

## User Setup Required

None - no external service configuration required. Migrations will run via `sqlx migrate run` when database is configured in later phases (Docker Compose, Plan 07).

## Next Phase Readiness
- Database schema complete for all downstream phases (auth, saju, subscriptions, A/B testing)
- Ready for Plan 06 (Redis configuration) and Plan 07 (Docker Compose with PostgreSQL 16 container)
- sqlx compile-time query checking will work once DATABASE_URL is configured

## Self-Check: PASSED

- All 7 migration files: FOUND
- SUMMARY.md: FOUND
- All 7 commit hashes verified: FOUND

---
*Phase: 01-project-infrastructure-database*
*Completed: 2026-03-26*
