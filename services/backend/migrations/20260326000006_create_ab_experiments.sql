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
