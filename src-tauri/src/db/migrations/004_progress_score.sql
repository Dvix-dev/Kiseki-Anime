-- =============================================================================
-- 004 · Puntuación del usuario
-- La nota que el usuario asigna en AniList se guarda junto al progreso local
-- para poder conciliarla con la copia remota. Se admite el rango 0-100, que
-- cubre los formatos de puntuación de AniList (punto, decimal y 100 puntos).
-- =============================================================================

ALTER TABLE anime_progress ADD COLUMN score INTEGER
    CHECK (score IS NULL OR (score >= 0 AND score <= 100));
