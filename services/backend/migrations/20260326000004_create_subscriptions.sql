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
