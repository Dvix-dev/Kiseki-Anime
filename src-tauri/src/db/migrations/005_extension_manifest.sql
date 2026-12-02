-- =============================================================================
-- 005 · Manifiesto completo de las extensiones instaladas
-- Permite reconstruir la extensión sin volver a descargar su manifiesto.
-- =============================================================================

ALTER TABLE installed_extensions ADD COLUMN manifest_json TEXT;
