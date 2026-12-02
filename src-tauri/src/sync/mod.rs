//! Motor de sincronización del progreso local.
//!
//! El flujo es siempre el mismo: el progreso se guarda primero en SQLite, se
//! encola y la cola se vacía contra el proveedor. Si algo falla, la entrada
//! permanece en la cola con su último error para reintentarla más adelante.

use serde::Serialize;

use crate::auth::{AniListOAuth, PROVIDER_ANILIST};
use crate::db::{Database, PendingSync};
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

fn send_entry(
    client: &AniListClient,
    access_token: &str,
    item: &PendingSync,
) -> Result<(), TrackingError> {
    client.save_entry(access_token, item.media_id, item.episode, item.status)
}
