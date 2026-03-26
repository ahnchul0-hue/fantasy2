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
