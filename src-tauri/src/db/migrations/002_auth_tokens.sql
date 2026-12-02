-- =============================================================================
-- 002 · Tokens OAuth2 de los proveedores de tracking
-- Se guardan en la base local (ignorada por Git); nunca salen del equipo.
-- =============================================================================

CREATE TABLE IF NOT EXISTS auth_tokens (
    provider      TEXT PRIMARY KEY NOT NULL,
    access_token  TEXT NOT NULL,
    refresh_token TEXT,
    token_type    TEXT NOT NULL DEFAULT 'Bearer',
    expires_at    INTEGER NOT NULL,
    updated_at    TEXT NOT NULL DEFAULT (datetime('now'))
);
