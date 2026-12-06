ALTER TABLE inventory_movements ADD COLUMN admin_user_id UUID REFERENCES admin_users(id) ON DELETE SET NULL;
CREATE INDEX inventory_movements_admin_created_idx ON inventory_movements (admin_user_id, created_at DESC);

CREATE TABLE IF NOT EXISTS storage_uploads (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    object_key TEXT NOT NULL UNIQUE CHECK (length(object_key) BETWEEN 1 AND 240),
    content_type TEXT NOT NULL CHECK (content_type IN ('image/jpeg', 'image/png', 'image/webp')),
    byte_size BIGINT NOT NULL CHECK (byte_size > 0 AND byte_size <= 5242880),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
