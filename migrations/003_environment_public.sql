-- migrate:up
-- Add is_public flag to environments for public content delivery
-- This is handled in JSONB data, no schema change needed for environments table
-- The serde default ensures backward compatibility

-- migrate:down
