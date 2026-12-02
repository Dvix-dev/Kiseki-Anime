//! Kiseki Anime — backend en Rust.
//!
//! La arquitectura mantiene separadas las responsabilidades:
//! - [`auth`]: autenticación OAuth2 con los proveedores de tracking.
//! - [`tracking`]: sincronización con AniList/MAL usando el token guardado.
//! - [`player`]: motor de reproducción (libmpv y shaders Anime4K).
//! - [`db`]: capa de persistencia local (SQLite).
//! - [`extensions`]: motor agnóstico de extensiones externas.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tauri::{Manager, State};

pub mod auth;
pub mod db;
pub mod extensions;
pub mod player;
pub mod sync;
pub mod tracking;

use auth::{AniListOAuth, PROVIDER_ANILIST};
use db::AnimeProgress;
use db::Database;
use sync::{PullOutcome, SyncOutcome};
use tracking::anilist::{connected_viewer, AniListClient, TrackingError, Viewer};

/// Nombre visible de la aplicación.
pub const APP_NAME: &str = "Kiseki Anime";

/// Versión del backend, tomada del manifiesto de Cargo.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Tiempo máximo que se espera la respuesta del navegador en el login.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(180);

/// Espera inicial antes del primer reintento automático de la cola.
const SYNC_RETRY_DELAY: Duration = Duration::from_secs(5);

/// Intervalo entre reintentos automáticos de la cola pendiente.
const SYNC_RETRY_INTERVAL: Duration = Duration::from_secs(300);

/// Estado compartido de la aplicación.
pub struct AppState {
    db: Arc<Mutex<Database>>,
}

/// Estado de la conexión con AniList expuesto al frontend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthStatus {
    /// Indica si hay credenciales OAuth configuradas en el backend.
    pub configured: bool,
    /// Indica si hay un token guardado.
    pub connected: bool,
    /// Instante de expiración del token (segundos UNIX).
    pub expires_at: Option<i64>,
}

fn lock_db(state: &AppState) -> Result<std::sync::MutexGuard<'_, Database>, String> {
    state
        .db
        .lock()
        .map_err(|_| "el estado de la base de datos está bloqueado".to_string())
}

fn status(database: &Database, configured: bool) -> Result<AuthStatus, String> {
    let token = database
        .get_token(PROVIDER_ANILIST)
        .map_err(|error| error.to_string())?;

    Ok(AuthStatus {
        configured,
        connected: token.is_some(),
        expires_at: token.map(|stored| stored.expires_at),
    })
}

/// Vacía la cola pendiente de AniList sin volver a encolar el progreso local.
fn flush_pending(database: &Database) -> Result<SyncOutcome, String> {
    let oauth = AniListOAuth::from_env().ok();

    sync::push_pending(database, oauth.as_ref(), &AniListClient::new())
        .map_err(|error| error.to_string())
}

/// Reintenta la cola pendiente en segundo plano al arrancar y cada cinco minutos.
///
/// Solo actúa si hay sesión y cambios sin enviar, de modo que la app no hace
/// peticiones de red cuando no hay nada que sincronizar.
fn spawn_automatic_sync(handle: tauri::AppHandle) {
    let _ = std::thread::spawn(move || {
        std::thread::sleep(SYNC_RETRY_DELAY);

        loop {
            {
                let state = handle.state::<AppState>();

                if let Ok(database) = lock_db(&state) {
                    let connected = database
                        .get_token(PROVIDER_ANILIST)
                        .ok()
                        .flatten()
                        .is_some();
                    let pending = database.pending_sync_count(PROVIDER_ANILIST).unwrap_or(0);

                    if connected && pending > 0 {
                        let _ = flush_pending(&database);
                    }
                };
            }

            std::thread::sleep(SYNC_RETRY_INTERVAL);
        }
    });
}

/// Devuelve el estado de la conexión con AniList.
#[tauri::command]
fn anilist_auth_status(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let database = lock_db(&state)?;
    status(&database, AniListOAuth::from_env().is_ok())
}

/// Inicia el flujo OAuth2 de AniList y guarda el token obtenido.
#[tauri::command]
async fn anilist_connect(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let oauth = AniListOAuth::from_env().map_err(|error| error.to_string())?;

    let token = tauri::async_runtime::spawn_blocking(move || auth::connect(&oauth, LOGIN_TIMEOUT))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;

    let database = lock_db(&state)?;
    database
        .save_token(&token.to_stored(PROVIDER_ANILIST))
        .map_err(|error| error.to_string())?;

    status(&database, true)
}

/// Devuelve la cuenta de AniList conectada, si la hay.
#[tauri::command]
async fn anilist_viewer(state: State<'_, AppState>) -> Result<Option<Viewer>, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        let oauth = AniListOAuth::from_env().ok();

        match connected_viewer(&database, oauth.as_ref(), &AniListClient::new()) {
            Ok(viewer) => Ok(Some(viewer)),
            Err(TrackingError::NotConnected) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Encola el progreso local y lo envía a AniList.
#[tauri::command]
async fn anilist_sync_progress(state: State<'_, AppState>) -> Result<SyncOutcome, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        database
            .enqueue_local_progress(PROVIDER_ANILIST)
            .map_err(|error| error.to_string())?;

        let oauth = AniListOAuth::from_env().ok();

        sync::push_pending(&database, oauth.as_ref(), &AniListClient::new())
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Importa la biblioteca de AniList al progreso local.
#[tauri::command]
async fn anilist_pull_list(state: State<'_, AppState>) -> Result<PullOutcome, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        let oauth = AniListOAuth::from_env().ok();

        sync::pull_library(&database, oauth.as_ref(), &AniListClient::new())
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Reintenta los cambios pendientes sin volver a encolar el progreso local.
#[tauri::command]
async fn anilist_retry_sync(state: State<'_, AppState>) -> Result<SyncOutcome, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        flush_pending(&database)
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Número de cambios locales pendientes de enviar a AniList.
#[tauri::command]
fn anilist_pending_sync(state: State<'_, AppState>) -> Result<i64, String> {
    let database = lock_db(&state)?;

    database
        .pending_sync_count(PROVIDER_ANILIST)
        .map_err(|error| error.to_string())
}

/// Devuelve el progreso guardado en local, del más reciente al más antiguo.
#[tauri::command]
fn list_progress(state: State<'_, AppState>) -> Result<Vec<AnimeProgress>, String> {
    let database = lock_db(&state)?;
    database.list_progress().map_err(|error| error.to_string())
}

/// Elimina el token de AniList del equipo.
#[tauri::command]
fn anilist_disconnect(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let database = lock_db(&state)?;
    database
        .delete_token(PROVIDER_ANILIST)
        .map_err(|error| error.to_string())?;

    status(&database, AniListOAuth::from_env().is_ok())
}

/// Arranca la aplicación de escritorio.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let directory = app.path().app_data_dir()?;
            let database = Database::open(directory.join("kiseki.db"))?;

            app.manage(AppState {
                db: Arc::new(Mutex::new(database)),
            });

            spawn_automatic_sync(app.handle().clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            anilist_auth_status,
            anilist_connect,
            anilist_viewer,
            anilist_sync_progress,
            anilist_retry_sync,
            anilist_pending_sync,
            anilist_pull_list,
            list_progress,
            anilist_disconnect
        ])
        .run(tauri::generate_context!())
        .expect("error al iniciar la ventana de Kiseki Anime");
}
