-- =============================================================================
-- 001 · Esquema inicial de Kiseki Anime
-- Ajustes de usuario, progreso de visionado y extensiones instaladas.
-- =============================================================================

CREATE TABLE IF NOT EXISTS user_settings (
    key        TEXT PRIMARY KEY NOT NULL,
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS anime_progress (
    anime_id         INTEGER PRIMARY KEY NOT NULL,
    title            TEXT    NOT NULL,
    episode          INTEGER NOT NULL DEFAULT 0 CHECK (episode >= 0),
    position_seconds INTEGER NOT NULL DEFAULT 0 CHECK (position_seconds >= 0),
    total_episodes   INTEGER CHECK (total_episodes IS NULL OR total_episodes > 0),
    status           TEXT    NOT NULL DEFAULT 'watching'
                     CHECK (status IN ('watching', 'completed', 'paused', 'dropped', 'planning')),
    updated_at       TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_anime_progress_status ON anime_progress (status);
CREATE INDEX IF NOT EXISTS idx_anime_progress_updated_at ON anime_progress (updated_at);

CREATE TABLE IF NOT EXISTS installed_extensions (
    id           TEXT PRIMARY KEY NOT NULL,
    name         TEXT NOT NULL,
    version      TEXT NOT NULL,
    manifest_url TEXT,
    enabled      INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
    installed_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_installed_extensions_enabled ON installed_extensions (enabled);
