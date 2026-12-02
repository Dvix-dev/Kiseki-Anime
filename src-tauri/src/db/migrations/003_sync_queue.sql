-- =============================================================================
-- 003 · Cola de sincronización de progreso
-- Cada cambio local pendiente de enviarse al proveedor de tracking. Una única
-- fila por (proveedor, anime) para que la última actualización gane.
-- =============================================================================

CREATE TABLE IF NOT EXISTS sync_queue (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    provider   TEXT    NOT NULL,
    media_id   INTEGER NOT NULL,
    episode    INTEGER NOT NULL CHECK (episode >= 0),
    status     TEXT    NOT NULL
               CHECK (status IN ('watching', 'completed', 'paused', 'dropped', 'planning')),
    attempts   INTEGER NOT NULL DEFAULT 0,
    last_error TEXT,
    created_at TEXT    NOT NULL DEFAULT (datetime('now')),
    UNIQUE (provider, media_id)
);

CREATE INDEX IF NOT EXISTS idx_sync_queue_provider ON sync_queue (provider);
