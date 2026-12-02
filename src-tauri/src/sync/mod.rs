//! Motor de sincronización del progreso local.
//!
//! El flujo de subida es siempre el mismo: el progreso se guarda primero en
//! SQLite, se encola y la cola se vacía contra el proveedor. Si algo falla, la
//! entrada permanece en la cola con su último error para reintentarla.
//!
//! La bajada importa la biblioteca del proveedor conciliando cada título por su
//! marca temporal: los cambios locales más recientes nunca se sobrescriben.

use serde::Serialize;

use crate::auth::mal::{MalOAuth, PROVIDER_MAL};
use crate::auth::{AniListOAuth, PROVIDER_ANILIST};
use crate::db::{AnimeProgress, Database, MediaStatus, PendingSync, StoredToken};
use crate::tracking::anilist::{self, AniListClient};
use crate::tracking::mal::{self, MalClient};
use crate::tracking::TrackingError;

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
    let token = anilist::fresh_token(database, oauth)?;

    drain_queue(
        database,
        PROVIDER_ANILIST,
        token,
        |token, item| {
            client.save_entry(
                &token.access_token,
                item.media_id,
                item.episode,
                item.status,
            )
        },
        |current| anilist::renew_session(database, oauth, current),
    )
}

/// Vacía la cola pendiente de MyAnimeList, renovando la sesión si hace falta.
pub fn push_mal_pending(
    database: &Database,
    oauth: Option<&MalOAuth>,
    client: &MalClient,
) -> Result<SyncOutcome, TrackingError> {
    let token = mal::fresh_token(database, oauth)?;

    drain_queue(
        database,
        PROVIDER_MAL,
        token,
        |token, item| {
            client.save_entry(
                &token.access_token,
                item.media_id,
                item.episode,
                item.status,
            )
        },
        |current| mal::renew_session(database, oauth, current),
    )
}

/// Importa la biblioteca de AniList al progreso local conciliando conflictos.
pub fn pull_library(
    database: &Database,
    oauth: Option<&AniListOAuth>,
    client: &AniListClient,
) -> Result<PullOutcome, TrackingError> {
    let viewer = with_session(database, oauth, |token| client.viewer(token))?;
    let entries = with_session(database, oauth, |token| client.library(token, viewer.id))?;

    let remote = entries
        .into_iter()
        .map(|entry| RemoteProgress {
            media_id: entry.media_id,
            title: entry.title,
            episode: entry.progress,
            total_episodes: entry.total_episodes,
            status: entry.status,
            score: entry.score,
            updated_at: entry.updated_at,
        })
        .collect();

    import_entries(database, PROVIDER_ANILIST, remote)
}

/// Importa la biblioteca de MyAnimeList al progreso local conciliando conflictos.
pub fn pull_mal_library(
    database: &Database,
    oauth: Option<&MalOAuth>,
    client: &MalClient,
) -> Result<PullOutcome, TrackingError> {
    let entries = with_mal_session(database, oauth, |token| client.library(token))?;

    let remote = entries
        .into_iter()
        .map(|entry| RemoteProgress {
            media_id: entry.media_id,
            title: entry.title,
            episode: entry.progress,
            total_episodes: entry.total_episodes,
            status: entry.status,
            score: entry.score,
            updated_at: entry.updated_at,
        })
        .collect();

    import_entries(database, PROVIDER_MAL, remote)
}

/// Entrada remota normalizada, independiente del proveedor.
struct RemoteProgress {
    media_id: i64,
    title: String,
    episode: i64,
    total_episodes: Option<i64>,
    status: MediaStatus,
    score: Option<i64>,
    updated_at: Option<i64>,
}

/// Consume la cola de un proveedor con renovación de sesión ante un 401.
fn drain_queue(
    database: &Database,
    provider: &str,
    mut token: StoredToken,
    send: impl Fn(&StoredToken, &PendingSync) -> Result<(), TrackingError>,
    renew: impl Fn(&StoredToken) -> Result<StoredToken, TrackingError>,
) -> Result<SyncOutcome, TrackingError> {
    let pending = database.list_pending_sync(provider)?;

    let mut synced = 0;
    let mut last_error = None;

    for item in pending {
        match send(&token, &item) {
            Ok(()) => {
                database.complete_sync(item.id)?;
                synced += 1;
            }
            Err(TrackingError::Unauthorized) => {
                let renewed = renew(&token)?;

                match send(&renewed, &item) {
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
        pending: database.pending_sync_count(provider)?,
        last_error,
    })
}

/// Concilia las entradas remotas con el progreso local de un proveedor.
///
/// Cada título se resuelve por marca temporal: gana la copia modificada más
/// recientemente. Un cambio local sin enviar (o posterior al remoto) se conserva
/// y se encola para subirlo; si el proveedor es más reciente, su episodio,
/// estado y puntuación sustituyen al progreso local.
fn import_entries(
    database: &Database,
    provider: &str,
    entries: Vec<RemoteProgress>,
) -> Result<PullOutcome, TrackingError> {
    let mut imported = 0;
    let mut skipped = 0;

    for entry in entries {
        let existing = database.get_progress(entry.media_id)?;

        if database.has_pending_sync(provider, entry.media_id)? {
            skipped += 1;
            continue;
        }

        if let Some(local) = &existing {
            let local_updated_at = database.progress_updated_at(entry.media_id)?;

            if local_changed_later(local_updated_at, entry.updated_at) {
                // El progreso local es el más reciente: se encola para enviarlo y
                // no se sobrescribe. La nota remota sí se hereda si el usuario
                // todavía no había puntuado el título en local.
                if local.score.is_none() && entry.score.is_some() {
                    let mut merged = local.clone();
                    merged.score = entry.score;
                    database.upsert_progress_at(&merged, local_updated_at)?;
                }

                database.enqueue_sync(provider, entry.media_id, local.episode, local.status)?;
                skipped += 1;
                continue;
            }
        }

        let position_seconds = match &existing {
            Some(local) if local.episode == entry.episode => local.position_seconds,
            _ => 0,
        };

        database.upsert_progress_at(
            &AnimeProgress {
                anime_id: entry.media_id,
                title: entry.title,
                episode: entry.episode,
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

/// Ejecuta una operación de AniList con token vigente y la reintenta tras renovar.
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

/// Ejecuta una operación de MAL con token vigente y la reintenta tras renovar.
fn with_mal_session<T>(
    database: &Database,
    oauth: Option<&MalOAuth>,
    action: impl Fn(&str) -> Result<T, TrackingError>,
) -> Result<T, TrackingError> {
    let token = mal::fresh_token(database, oauth)?;

    match action(&token.access_token) {
        Err(TrackingError::Unauthorized) => {
            let renewed = mal::renew_session(database, oauth, &token)?;
            action(&renewed.access_token)
        }
        result => result,
    }
}
