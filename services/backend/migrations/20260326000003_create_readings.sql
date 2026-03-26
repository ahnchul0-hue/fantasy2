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
