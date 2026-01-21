-- Performance Indexes Migration
-- Adds indexes for common query patterns

-- migrate:up

-- Composite index for tenant + collection queries (most common pattern)
CREATE INDEX IF NOT EXISTS idx_storage_data_tenant_collection
    ON storage_data(collection, (data->>'tenant_id'));

-- Index for entity queries by entity_type_id
CREATE INDEX IF NOT EXISTS idx_storage_data_entity_type
    ON storage_data((data->>'entity_type_id'))
    WHERE collection = 'entities';

-- Index for entity version status filtering
CREATE INDEX IF NOT EXISTS idx_storage_data_status
    ON storage_data((data->>'status'))
    WHERE collection IN ('entities', 'entity_versions');

-- Index for versioned content queries (entity_id, category_id, entity_type_id)
CREATE INDEX IF NOT EXISTS idx_storage_data_parent_id
    ON storage_data((data->>'entity_id'))
    WHERE collection = 'entity_versions';

CREATE INDEX IF NOT EXISTS idx_storage_data_category_parent
    ON storage_data((data->>'category_id'))
    WHERE collection = 'category_versions';

CREATE INDEX IF NOT EXISTS idx_storage_data_entity_type_parent
    ON storage_data((data->>'entity_type_id'))
    WHERE collection = 'entity_type_versions';

-- Index for scheduling queries (publish_at, unpublish_at)
CREATE INDEX IF NOT EXISTS idx_storage_data_publish_at
    ON storage_data((data->>'publish_at'))
    WHERE collection = 'entity_versions' AND data->>'publish_at' IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_storage_data_unpublish_at
    ON storage_data((data->>'unpublish_at'))
    WHERE collection = 'entity_versions' AND data->>'unpublish_at' IS NOT NULL;

-- Index for workflow queries
CREATE INDEX IF NOT EXISTS idx_storage_data_workflow_entity_type
    ON storage_data((data->>'entity_type_id'))
    WHERE collection = 'workflows';

-- Index for attachment queries by type
CREATE INDEX IF NOT EXISTS idx_storage_data_attachment_type
    ON storage_data((data->>'attachment_type_id'))
    WHERE collection = 'attachments';

-- Index for user queries by email (for login)
CREATE INDEX IF NOT EXISTS idx_storage_data_email
    ON storage_data((data->>'email'))
    WHERE collection = 'users';

-- Index for created_at ordering
CREATE INDEX IF NOT EXISTS idx_storage_data_created_at
    ON storage_data(created_at DESC);

-- Index for updated_at ordering
CREATE INDEX IF NOT EXISTS idx_storage_data_updated_at
    ON storage_data(updated_at DESC);

-- Full-text search index for entity content
CREATE INDEX IF NOT EXISTS idx_storage_data_fts
    ON storage_data USING GIN (to_tsvector('english', data::text))
    WHERE collection IN ('entities', 'entity_versions');

-- migrate:down
