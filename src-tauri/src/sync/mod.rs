//! Motor de sincronización del progreso local.
//!
//! El flujo de subida es siempre el mismo: el progreso se guarda primero en
//! SQLite, se encola y la cola se vacía contra el proveedor. Si algo falla, la
//! entrada permanece en la cola con su último error para reintentarla.
//!
//! La bajada importa la biblioteca del proveedor respetando los cambios
//! locales que aún están pendientes de enviar: esos nunca se sobrescriben.

use serde::Serialize;

use crate::auth::{AniListOAuth, PROVIDER_ANILIST};
use crate::db::{AnimeProgress, Database, PendingSync};
use crate::tracking::anilist::{self, AniListClient, TrackingError};

/// Resultado de un intento de sincronización.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncOutcome {
    /// Cambios enviados correctamente.
    pub synced: usize,
    /// Cambios que siguen pendientes.
    pub pending: i64,
    /// Último error encontrado, si alguno falló.
    pub last_error: Option<String>,
}

/// Resultado de importar la biblioteca del proveedor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PullOutcome {
    /// Títulos importados o actualizados.
    pub imported: usize,
    /// Títulos omitidos por tener cambios locales pendientes o más recientes.
    pub skipped: usize,
}

/// Vacía la cola pendiente de AniList, renovando la sesión si hace falta.
pub fn push_pending(
    database: &Database,
    oauth: Option<&AniListOAuth>,
    client: &AniListClient,
) -> Result<SyncOutcome, TrackingError> {
    let mut token = anilist::fresh_token(database, oauth)?;
    let pending = database.list_pending_sync(PROVIDER_ANILIST)?;

    let mut synced = 0;
    let mut last_error = None;

    for item in pending {
        match send_entry(client, &token.access_token, &item) {
            Ok(()) => {
                database.complete_sync(item.id)?;
                synced += 1;
            }
            Err(TrackingError::Unauthorized) => {
                let renewed = anilist::renew_session(database, oauth, &token)?;

                match send_entry(client, &renewed.access_token, &item) {
                    Ok(()) => {
                        database.complete_sync(item.id)?;
                        synced += 1;
                        token = renewed;
                    }
                    Err(error) => {
                        let message = error.to_string();
                        database.fail_sync(item.id, &message)?;
                        last_error = Some(message);
                    }
                }
            }
            Err(error) => {
                let message = error.to_string();
                database.fail_sync(item.id, &message)?;
                last_error = Some(message);
            }
        }
    }

    Ok(SyncOutcome {
        synced,
        pending: database.pending_sync_count(PROVIDER_ANILIST)?,
        last_error,
    })
}

/// Importa la biblioteca de AniList al progreso local conciliando conflictos.
///
/// Cada título se resuelve por marca temporal: gana la copia modificada más
/// recientemente. Un cambio local sin enviar (o posterior al remoto) se conserva
/// y se encola para subirlo; si AniList es más reciente, su episodio, estado y
/// puntuación sustituyen al progreso local.
pub fn pull_library(
    database: &Database,
    oauth: Option<&AniListOAuth>,
    client: &AniListClient,
) -> Result<PullOutcome, TrackingError> {
    let viewer = with_session(database, oauth, |token| client.viewer(token))?;
    let entries = with_session(database, oauth, |token| client.library(token, viewer.id))?;

    let mut imported = 0;
    let mut skipped = 0;

    for entry in entries {
        let existing = database.get_progress(entry.media_id)?;

        if database.has_pending_sync(PROVIDER_ANILIST, entry.media_id)? {
            skipped += 1;
            continue;
        }

        if let Some(local) = &existing {
            let local_updated_at = database.progress_updated_at(entry.media_id)?;

            if local_changed_later(local_updated_at, entry.updated_at) {
                // El cambio local es el más reciente: se encola para enviarlo y
                // no se sobrescribe con una copia remota más antigua.
                database.enqueue_sync(
                    PROVIDER_ANILIST,
                    entry.media_id,
                    local.episode,
                    local.status,
                )?;
                skipped += 1;
                continue;
            }
        }

        let position_seconds = match &existing {
            Some(local) if local.episode == entry.progress => local.position_seconds,
            _ => 0,
        };

        database.upsert_progress_at(
            &AnimeProgress {
                anime_id: entry.media_id,
                title: entry.title,
                episode: entry.progress,
                position_seconds,
                total_episodes: entry.total_episodes,
                status: entry.status,
                score: entry.score,
                updated_at: String::new(),
            },
            entry.updated_at,
        )?;

        imported += 1;
    }

    Ok(PullOutcome { imported, skipped })
}

/// Indica si la copia local es posterior a la remota.
///
/// Sin marca remota no hay forma de comparar, así que se aplica la remota: es
/// la fuente de verdad para la importación inicial.
fn local_changed_later(local: Option<i64>, remote: Option<i64>) -> bool {
    matches!((local, remote), (Some(local), Some(remote)) if local > remote)
}

/// Ejecuta una operación con token vigente y la reintenta una vez tras renovar.
fn with_session<T>(
    database: &Database,
    oauth: Option<&AniListOAuth>,
    action: impl Fn(&str) -> Result<T, TrackingError>,
) -> Result<T, TrackingError> {
    let token = anilist::fresh_token(database, oauth)?;

    match action(&token.access_token) {
        Err(TrackingError::Unauthorized) => {
            let renewed = anilist::renew_session(database, oauth, &token)?;
            action(&renewed.access_token)
        }
        result => result,
    }
}

fn send_entry(
    client: &AniListClient,
    access_token: &str,
    item: &PendingSync,
) -> Result<(), TrackingError> {
    client.save_entry(access_token, item.media_id, item.episode, item.status)
}
