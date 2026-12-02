//! Cola persistente de cambios pendientes de sincronizar.
//!
//! El progreso se registra primero en local y se encola aquí; el envío al
//! proveedor consume la cola. Si el envío falla, la entrada permanece con su
//! contador de intentos y el último error, de modo que nada se pierde si no hay
//! conexión.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use super::{Database, DbResult, MediaStatus};

/// Cambio local pendiente de enviar al proveedor de tracking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingSync {
    /// Identificador de la fila en la cola.
    pub id: i64,
    /// Proveedor de destino (`anilist`, `mal`).
    pub provider: String,
    /// ID del anime en el proveedor.
    pub media_id: i64,
    /// Último episodio visto.
    pub episode: i64,
    /// Estado de visionado.
    pub status: MediaStatus,
    /// Número de intentos fallidos.
    pub attempts: i64,
    /// Mensaje del último fallo, si lo hubo.
    pub last_error: Option<String>,
}

impl Database {
    /// Encola (o actualiza) el progreso de un anime.
    pub fn enqueue_sync(
        &self,
        provider: &str,
        media_id: i64,
        episode: i64,
        status: MediaStatus,
    ) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO sync_queue (provider, media_id, episode, status, attempts, last_error, created_at) \
             VALUES (?1, ?2, ?3, ?4, 0, NULL, datetime('now')) \
             ON CONFLICT(provider, media_id) DO UPDATE SET \
                episode = excluded.episode, \
                status = excluded.status, \
                attempts = 0, \
                last_error = NULL",
            params![provider, media_id, episode, status.as_str()],
        )?;

        Ok(())
    }

    /// Encola todas las entradas de progreso local para un proveedor.
    pub fn enqueue_local_progress(&self, provider: &str) -> DbResult<usize> {
        let rows = self.list_progress()?;

        for row in &rows {
            self.enqueue_sync(provider, row.anime_id, row.episode, row.status)?;
        }

        Ok(rows.len())
    }

    /// Cambios pendientes de un proveedor, del más antiguo al más reciente.
    pub fn list_pending_sync(&self, provider: &str) -> DbResult<Vec<PendingSync>> {
        let mut statement = self.conn.prepare(
            "SELECT id, provider, media_id, episode, status, attempts, last_error \
             FROM sync_queue WHERE provider = ?1 ORDER BY id ASC",
        )?;

        let rows = statement
            .query_map([provider], |row| {
                let status: String = row.get("status")?;

                Ok(PendingSync {
                    id: row.get("id")?,
                    provider: row.get("provider")?,
                    media_id: row.get("media_id")?,
                    episode: row.get("episode")?,
                    status: MediaStatus::parse(&status).unwrap_or(MediaStatus::Watching),
                    attempts: row.get("attempts")?,
                    last_error: row.get("last_error")?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    /// Indica si un anime tiene cambios locales sin enviar.
    pub fn has_pending_sync(&self, provider: &str, media_id: i64) -> DbResult<bool> {
        let found: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM sync_queue WHERE provider = ?1 AND media_id = ?2",
                params![provider, media_id],
                |row| row.get(0),
            )
            .optional()?;

        Ok(found.is_some())
    }

    /// Número de cambios pendientes de un proveedor.
    pub fn pending_sync_count(&self, provider: &str) -> DbResult<i64> {
        let total = self.conn.query_row(
            "SELECT COUNT(*) FROM sync_queue WHERE provider = ?1",
            [provider],
            |row| row.get(0),
        )?;

        Ok(total)
    }

    /// Elimina una entrada ya sincronizada.
    pub fn complete_sync(&self, id: i64) -> DbResult<bool> {
        let affected = self
            .conn
            .execute("DELETE FROM sync_queue WHERE id = ?1", [id])?;

        Ok(affected > 0)
    }

    /// Registra un fallo de sincronización sin perder el cambio.
    pub fn fail_sync(&self, id: i64, error: &str) -> DbResult<bool> {
        let affected = self.conn.execute(
            "UPDATE sync_queue SET attempts = attempts + 1, last_error = ?2 WHERE id = ?1",
            params![id, error],
        )?;

        Ok(affected > 0)
    }
}
