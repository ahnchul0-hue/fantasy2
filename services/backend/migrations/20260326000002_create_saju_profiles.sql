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
