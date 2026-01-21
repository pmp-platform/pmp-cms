-- PMP-CMS Initial Schema
-- Uses JSONB for flexible data storage while maintaining collection structure

-- migrate:up

-- Generic storage table that stores all collections
-- Each collection is stored with its name, id, and data as JSONB
CREATE TABLE IF NOT EXISTS storage_data (
    collection VARCHAR(255) NOT NULL,
    id UUID NOT NULL,
    data JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (collection, id)
);

-- Index for faster collection lookups
CREATE INDEX IF NOT EXISTS idx_storage_data_collection ON storage_data(collection);

-- Index for JSONB data queries
CREATE INDEX IF NOT EXISTS idx_storage_data_gin ON storage_data USING GIN (data);

-- Index for tenant_id filtering (common query pattern)
CREATE INDEX IF NOT EXISTS idx_storage_data_tenant ON storage_data((data->>'tenant_id'));

-- Index for external_id filtering
CREATE INDEX IF NOT EXISTS idx_storage_data_external_id ON storage_data((data->>'external_id'));

-- Function to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Trigger to auto-update updated_at
DROP TRIGGER IF EXISTS update_storage_data_updated_at ON storage_data;
CREATE TRIGGER update_storage_data_updated_at
    BEFORE UPDATE ON storage_data
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- migrate:down
