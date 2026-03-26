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
