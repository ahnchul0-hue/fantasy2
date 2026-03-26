# Plan 05: Design and Create PostgreSQL Schema + Migrations

```yaml
wave: 3
depends_on: ["PLAN-01-monorepo-structure", "PLAN-02-rust-workspace"]
files_modified:
  - services/backend/migrations/20260326000001_create_users.sql
  - services/backend/migrations/20260326000002_create_saju_profiles.sql
  - services/backend/migrations/20260326000003_create_readings.sql
  - services/backend/migrations/20260326000004_create_subscriptions.sql
  - services/backend/migrations/20260326000005_create_usage_quotas.sql
  - services/backend/migrations/20260326000006_create_ab_experiments.sql
  - services/backend/migrations/20260326000007_create_indexes.sql
autonomous: true
requirements: []
```

## Goal

Create all PostgreSQL tables defined in the research phase using sqlx migrations. The schema must support all downstream phases (auth, saju profiles, readings, subscriptions, A/B testing). All migrations must run successfully against a PostgreSQL 16 instance.

## must_haves

- 8 tables created: `users`, `saju_profiles`, `readings`, `subscriptions`, `usage_quotas`, `ab_experiments`, `ab_assignments`, `expert_reviews`
- JSONB columns for `saju_profiles.pillars`, `saju_profiles.five_elements`, `saju_profiles.ten_gods` (D-09)
- All foreign key constraints with `ON DELETE CASCADE`
- Unique constraints on `(provider, provider_id)` in users, `(user_id)` in saju_profiles, `(user_id, feature, period_type, period_start)` in usage_quotas
- Composite index on `readings(user_id, reading_type, created_at)`
- All migration files in `services/backend/migrations/` with sqlx-compatible naming (D-10)
- Migrations run without errors on PostgreSQL 16

## Tasks

<task id="05.1">
<title>Create users table migration</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 6: PostgreSQL Schema - users table)
</read_first>
<action>
Create `services/backend/migrations/20260326000001_create_users.sql`:

```sql
-- Create users table
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    provider VARCHAR(20) NOT NULL,
    provider_id VARCHAR(255) NOT NULL,
    email VARCHAR(255),
    nickname VARCHAR(100),
    birth_date DATE,
    birth_time TIME,
    birth_type VARCHAR(10) NOT NULL DEFAULT 'solar',
    is_leap_month BOOLEAN NOT NULL DEFAULT FALSE,
    gender VARCHAR(10),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_users_provider UNIQUE (provider, provider_id),
    CONSTRAINT chk_birth_type CHECK (birth_type IN ('solar', 'lunar')),
    CONSTRAINT chk_provider CHECK (provider IN ('kakao', 'naver', 'apple', 'google'))
);

-- Index for email lookups
CREATE INDEX idx_users_email ON users (email) WHERE email IS NOT NULL;
```
</action>
<acceptance_criteria>
- `test -f services/backend/migrations/20260326000001_create_users.sql && echo "exists"` outputs "exists"
- `grep "CREATE TABLE users" services/backend/migrations/20260326000001_create_users.sql` confirms table creation
- `grep "gen_random_uuid()" services/backend/migrations/20260326000001_create_users.sql` confirms UUID default
- `grep "UNIQUE (provider, provider_id)" services/backend/migrations/20260326000001_create_users.sql` confirms unique constraint
- `grep "birth_type" services/backend/migrations/20260326000001_create_users.sql` confirms birth_type column
- `grep "is_leap_month" services/backend/migrations/20260326000001_create_users.sql` confirms leap month flag
</acceptance_criteria>
</task>

<task id="05.2">
<title>Create saju_profiles table migration</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 6: saju_profiles table)
</read_first>
<action>
Create `services/backend/migrations/20260326000002_create_saju_profiles.sql`:

```sql
-- Create saju_profiles table (D-09: JSONB for flexible saju data)
CREATE TABLE saju_profiles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    pillars JSONB NOT NULL,
    five_elements JSONB NOT NULL,
    ten_gods JSONB NOT NULL,
    base_interpretation TEXT,
    interpretation_version VARCHAR(50),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_saju_profiles_user UNIQUE (user_id)
);

-- Index for user_id lookups (covered by unique constraint, but explicit for clarity)
CREATE INDEX idx_saju_profiles_user_id ON saju_profiles (user_id);
```
</action>
<acceptance_criteria>
- `test -f services/backend/migrations/20260326000002_create_saju_profiles.sql && echo "exists"` outputs "exists"
- `grep "CREATE TABLE saju_profiles" services/backend/migrations/20260326000002_create_saju_profiles.sql` confirms table
- `grep "JSONB NOT NULL" services/backend/migrations/20260326000002_create_saju_profiles.sql` confirms JSONB columns
- `grep "REFERENCES users(id) ON DELETE CASCADE" services/backend/migrations/20260326000002_create_saju_profiles.sql` confirms FK
- `grep "UNIQUE (user_id)" services/backend/migrations/20260326000002_create_saju_profiles.sql` confirms unique constraint
- `grep "base_interpretation" services/backend/migrations/20260326000002_create_saju_profiles.sql` confirms interpretation storage
- `grep "interpretation_version" services/backend/migrations/20260326000002_create_saju_profiles.sql` confirms version tracking
</acceptance_criteria>
</task>

<task id="05.3">
<title>Create readings table migration</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 6: readings table)
</read_first>
<action>
Create `services/backend/migrations/20260326000003_create_readings.sql`:

```sql
-- Create readings table
CREATE TABLE readings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    reading_type VARCHAR(30) NOT NULL,
    target_date DATE,
    partner_profile_id UUID REFERENCES saju_profiles(id) ON DELETE SET NULL,
    saju_data JSONB NOT NULL,
    prompt_version VARCHAR(50) NOT NULL,
    ai_response TEXT NOT NULL,
    variant_id VARCHAR(50),
    image_url VARCHAR(500),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_reading_type CHECK (reading_type IN ('basic', 'compatibility', 'daily', 'monthly', 'consultation'))
);

-- Composite index for user reading history queries
CREATE INDEX idx_readings_user_type_date ON readings (user_id, reading_type, created_at DESC);

-- Index for A/B test analysis
CREATE INDEX idx_readings_variant ON readings (variant_id) WHERE variant_id IS NOT NULL;
```
</action>
<acceptance_criteria>
- `test -f services/backend/migrations/20260326000003_create_readings.sql && echo "exists"` outputs "exists"
- `grep "CREATE TABLE readings" services/backend/migrations/20260326000003_create_readings.sql` confirms table
- `grep "reading_type VARCHAR(30)" services/backend/migrations/20260326000003_create_readings.sql` confirms column
- `grep "saju_data JSONB NOT NULL" services/backend/migrations/20260326000003_create_readings.sql` confirms JSONB
- `grep "prompt_version" services/backend/migrations/20260326000003_create_readings.sql` confirms version tracking
- `grep "idx_readings_user_type_date" services/backend/migrations/20260326000003_create_readings.sql` confirms composite index
</acceptance_criteria>
</task>

<task id="05.4">
<title>Create subscriptions table migration</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 6: subscriptions table)
</read_first>
<action>
Create `services/backend/migrations/20260326000004_create_subscriptions.sql`:

```sql
-- Create subscriptions table
CREATE TABLE subscriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    tier VARCHAR(20) NOT NULL,
    store VARCHAR(20) NOT NULL,
    store_transaction_id VARCHAR(255),
    status VARCHAR(20) NOT NULL DEFAULT 'active',
    current_period_start TIMESTAMPTZ,
    current_period_end TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_tier CHECK (tier IN ('free', 'per_reading', 'standard', 'premium')),
    CONSTRAINT chk_store CHECK (store IN ('apple', 'google')),
    CONSTRAINT chk_status CHECK (status IN ('active', 'expired', 'cancelled', 'grace_period'))
);

-- Index for user subscription lookups
CREATE INDEX idx_subscriptions_user_id ON subscriptions (user_id);

-- Index for active subscription checks
CREATE INDEX idx_subscriptions_active ON subscriptions (user_id, status) WHERE status = 'active';
```
</action>
<acceptance_criteria>
- `test -f services/backend/migrations/20260326000004_create_subscriptions.sql && echo "exists"` outputs "exists"
- `grep "CREATE TABLE subscriptions" services/backend/migrations/20260326000004_create_subscriptions.sql` confirms table
- `grep "tier VARCHAR(20)" services/backend/migrations/20260326000004_create_subscriptions.sql` confirms tier column
- `grep "'free', 'per_reading', 'standard', 'premium'" services/backend/migrations/20260326000004_create_subscriptions.sql` confirms tier values
- `grep "store_transaction_id" services/backend/migrations/20260326000004_create_subscriptions.sql` confirms store ID column
</acceptance_criteria>
</task>

<task id="05.5">
<title>Create usage_quotas table migration</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 6: usage_quotas table)
</read_first>
<action>
Create `services/backend/migrations/20260326000005_create_usage_quotas.sql`:

```sql
-- Create usage_quotas table
CREATE TABLE usage_quotas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    feature VARCHAR(30) NOT NULL,
    period_type VARCHAR(10) NOT NULL,
    period_start DATE NOT NULL,
    usage_count INTEGER NOT NULL DEFAULT 0,
    quota_limit INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_usage_quotas UNIQUE (user_id, feature, period_type, period_start),
    CONSTRAINT chk_feature CHECK (feature IN ('daily_fortune', 'monthly_fortune', 'compatibility', 'consultation')),
    CONSTRAINT chk_period_type CHECK (period_type IN ('daily', 'monthly')),
    CONSTRAINT chk_usage_count CHECK (usage_count >= 0),
    CONSTRAINT chk_quota_limit CHECK (quota_limit > 0)
);

-- Index for quota lookup
CREATE INDEX idx_usage_quotas_user_feature ON usage_quotas (user_id, feature, period_type, period_start);
```
</action>
<acceptance_criteria>
- `test -f services/backend/migrations/20260326000005_create_usage_quotas.sql && echo "exists"` outputs "exists"
- `grep "CREATE TABLE usage_quotas" services/backend/migrations/20260326000005_create_usage_quotas.sql` confirms table
- `grep "UNIQUE (user_id, feature, period_type, period_start)" services/backend/migrations/20260326000005_create_usage_quotas.sql` confirms unique constraint
- `grep "usage_count INTEGER" services/backend/migrations/20260326000005_create_usage_quotas.sql` confirms counter column
- `grep "quota_limit INTEGER" services/backend/migrations/20260326000005_create_usage_quotas.sql` confirms limit column
</acceptance_criteria>
</task>

<task id="05.6">
<title>Create A/B experiments, assignments, and expert_reviews table migration</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/.planning/phases/01-project-infrastructure-database/01-RESEARCH.md (Section 6: ab_experiments, ab_assignments, expert_reviews tables)
</read_first>
<action>
Create `services/backend/migrations/20260326000006_create_ab_experiments.sql`:

```sql
-- Create ab_experiments table
CREATE TABLE ab_experiments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    description TEXT,
    status VARCHAR(20) NOT NULL DEFAULT 'draft',
    variants JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_experiment_status CHECK (status IN ('draft', 'active', 'completed'))
);

-- Create ab_assignments table (sticky variant assignment)
CREATE TABLE ab_assignments (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    experiment_id UUID NOT NULL REFERENCES ab_experiments(id) ON DELETE CASCADE,
    variant_id VARCHAR(50) NOT NULL,
    assigned_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, experiment_id)
);

-- Create expert_reviews table
CREATE TABLE expert_reviews (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    reading_id UUID NOT NULL REFERENCES readings(id) ON DELETE CASCADE,
    reviewer_id UUID NOT NULL,
    theory_score SMALLINT NOT NULL,
    naturalness_score SMALLINT NOT NULL,
    practicality_score SMALLINT NOT NULL,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT chk_theory_score CHECK (theory_score BETWEEN 1 AND 5),
    CONSTRAINT chk_naturalness_score CHECK (naturalness_score BETWEEN 1 AND 5),
    CONSTRAINT chk_practicality_score CHECK (practicality_score BETWEEN 1 AND 5)
);

-- Index for experiment status
CREATE INDEX idx_ab_experiments_status ON ab_experiments (status);

-- Index for reviews by reading
CREATE INDEX idx_expert_reviews_reading ON expert_reviews (reading_id);
```
</action>
<acceptance_criteria>
- `test -f services/backend/migrations/20260326000006_create_ab_experiments.sql && echo "exists"` outputs "exists"
- `grep "CREATE TABLE ab_experiments" services/backend/migrations/20260326000006_create_ab_experiments.sql` confirms experiments table
- `grep "CREATE TABLE ab_assignments" services/backend/migrations/20260326000006_create_ab_experiments.sql` confirms assignments table
- `grep "CREATE TABLE expert_reviews" services/backend/migrations/20260326000006_create_ab_experiments.sql` confirms reviews table
- `grep "theory_score SMALLINT" services/backend/migrations/20260326000006_create_ab_experiments.sql` confirms score columns
- `grep "BETWEEN 1 AND 5" services/backend/migrations/20260326000006_create_ab_experiments.sql` confirms score constraints
- `grep "PRIMARY KEY (user_id, experiment_id)" services/backend/migrations/20260326000006_create_ab_experiments.sql` confirms composite PK
</acceptance_criteria>
</task>

<task id="05.7">
<title>Create updated_at trigger function migration</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/backend/migrations/ (list existing migrations)
</read_first>
<action>
Create `services/backend/migrations/20260326000007_create_updated_at_trigger.sql`:

```sql
-- Create a reusable trigger function for auto-updating updated_at
CREATE OR REPLACE FUNCTION trigger_set_updated_at()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Apply to all tables with updated_at column
CREATE TRIGGER set_updated_at_users
    BEFORE UPDATE ON users
    FOR EACH ROW
    EXECUTE FUNCTION trigger_set_updated_at();

CREATE TRIGGER set_updated_at_saju_profiles
    BEFORE UPDATE ON saju_profiles
    FOR EACH ROW
    EXECUTE FUNCTION trigger_set_updated_at();

CREATE TRIGGER set_updated_at_subscriptions
    BEFORE UPDATE ON subscriptions
    FOR EACH ROW
    EXECUTE FUNCTION trigger_set_updated_at();

CREATE TRIGGER set_updated_at_ab_experiments
    BEFORE UPDATE ON ab_experiments
    FOR EACH ROW
    EXECUTE FUNCTION trigger_set_updated_at();
```
</action>
<acceptance_criteria>
- `test -f services/backend/migrations/20260326000007_create_updated_at_trigger.sql && echo "exists"` outputs "exists"
- `grep "trigger_set_updated_at" services/backend/migrations/20260326000007_create_updated_at_trigger.sql` confirms function name
- `grep "BEFORE UPDATE ON users" services/backend/migrations/20260326000007_create_updated_at_trigger.sql` confirms users trigger
- `grep "BEFORE UPDATE ON saju_profiles" services/backend/migrations/20260326000007_create_updated_at_trigger.sql` confirms profiles trigger
- `grep "BEFORE UPDATE ON subscriptions" services/backend/migrations/20260326000007_create_updated_at_trigger.sql` confirms subscriptions trigger
</acceptance_criteria>
</task>

<task id="05.8">
<title>Verify migrations run successfully against PostgreSQL 16</title>
<read_first>
- /Users/ahnchul0/Downloads/saju/services/backend/migrations/ (list all migration files)
</read_first>
<action>
Start a PostgreSQL 16 instance (via Docker or local install) and run:

```bash
# Start PostgreSQL if using Docker
docker run --name saju-pg-test -e POSTGRES_DB=saju_test -e POSTGRES_USER=test -e POSTGRES_PASSWORD=test -p 5433:5432 -d postgres:16-alpine

# Wait for postgres to be ready
sleep 3

# Run migrations
cd services/backend
DATABASE_URL="postgres://test:test@localhost:5433/saju_test" sqlx migrate run

# Verify all tables exist
PGPASSWORD=test psql -h localhost -p 5433 -U test -d saju_test -c "\dt"

# Cleanup
docker stop saju-pg-test && docker rm saju-pg-test
```

If sqlx CLI is not installed, install it first: `cargo install sqlx-cli --no-default-features --features rustls,postgres`

All migrations must apply without errors. The `\dt` output must show all 8 tables: users, saju_profiles, readings, subscriptions, usage_quotas, ab_experiments, ab_assignments, expert_reviews.
</action>
<acceptance_criteria>
- All 7 migration files execute without errors
- `\dt` output includes table `users`
- `\dt` output includes table `saju_profiles`
- `\dt` output includes table `readings`
- `\dt` output includes table `subscriptions`
- `\dt` output includes table `usage_quotas`
- `\dt` output includes table `ab_experiments`
- `\dt` output includes table `ab_assignments`
- `\dt` output includes table `expert_reviews`
</acceptance_criteria>
</task>

## Verification

After all tasks complete:
1. 7 migration files exist in `services/backend/migrations/`
2. All migrations run against PostgreSQL 16 without errors
3. All 8 tables are created with correct schema (columns, types, constraints)
4. `updated_at` triggers are active on tables with that column

---
*Plan: 05-postgresql-schema*
*Phase: 01-project-infrastructure-database*
*Wave: 3*
