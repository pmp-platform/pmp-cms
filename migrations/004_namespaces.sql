-- Namespaces Migration
-- Adds GIN index for namespace_ids filtering on entities, attachments, and views

-- migrate:up

-- GIN index for namespace_ids array filtering
-- This enables efficient queries like:
-- WHERE data->'namespace_ids' ? 'namespace-uuid'
-- WHERE data->'namespace_ids' @> '["uuid1", "uuid2"]'::jsonb
CREATE INDEX IF NOT EXISTS idx_storage_data_namespace_ids
    ON storage_data USING GIN ((data->'namespace_ids'))
    WHERE collection IN ('entities', 'attachments', 'views');

-- Index for namespace collection queries
CREATE INDEX IF NOT EXISTS idx_storage_data_namespace_external_id
    ON storage_data((data->>'external_id'))
    WHERE collection = 'namespaces';

-- migrate:down
