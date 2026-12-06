ALTER TABLE admin_users DROP CONSTRAINT IF EXISTS admin_users_role_check;
UPDATE admin_users SET role = 'admin' WHERE role = 'editor';
ALTER TABLE admin_users ADD CONSTRAINT admin_users_role_check CHECK (role IN ('super_admin', 'admin'));

ALTER TABLE sessions ADD COLUMN token_hash TEXT;
ALTER TABLE sessions ADD COLUMN csrf_token_hash TEXT;
CREATE UNIQUE INDEX sessions_token_hash_uidx ON sessions (token_hash) WHERE token_hash IS NOT NULL;
CREATE INDEX sessions_admin_expiry_idx ON sessions (admin_user_id, expires_at);

CREATE TABLE security_audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    admin_user_id UUID REFERENCES admin_users(id) ON DELETE SET NULL,
    event TEXT NOT NULL CHECK (event IN ('login_success', 'login_failure', 'logout', 'authorization_denied')),
    ip_address INET,
    user_agent TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(metadata) = 'object'),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX security_audit_logs_created_idx ON security_audit_logs (created_at DESC);
CREATE INDEX security_audit_logs_admin_idx ON security_audit_logs (admin_user_id, created_at DESC);
