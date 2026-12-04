//! Kiseki Anime — backend en Rust.
//!
//! La arquitectura mantiene separadas las responsabilidades:
//! - [`auth`]: autenticación OAuth2 con los proveedores de tracking.
//! - [`tracking`]: sincronización con AniList/MAL usando el token guardado.
//! - [`player`]: motor de reproducción (mpv controlado por IPC).
//! - [`db`]: capa de persistencia local (SQLite).
//! - [`extensions`]: motor agnóstico de extensiones externas.
//! - [`updates`]: comprobación de actualizaciones contra las releases de GitHub.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{Emitter, Manager, State};

pub mod auth;
pub mod credentials;
pub mod db;
pub mod extensions;
pub mod mobile;
pub mod player;
pub mod settings;
pub mod sync;
pub mod tracking;
pub mod updates;

use auth::mal::{MalOAuth, PROVIDER_MAL};
use auth::{AniListOAuth, PROVIDER_ANILIST};
use credentials::{CredentialInput, CredentialView};
use db::backup::{
    automatic_backup, automatic_backups_enabled, export_backup, import_backup, BackupSummary,
    AUTOMATIC_BACKUP_SETTING,
};
use db::{AnimeProgress, Database, InstalledExtension};
use extensions::{
    installed_extension, AnimeRequest, EpisodeSummary, HttpExtension, ManifestLoader, SearchQuery,
    SearchResultItem, SourceExtension, StreamRequest, StreamSource,
};
use player::aniskip::{AniSkipClient, SkipTime};
use player::external::{launch_external_player, ExternalPlaybackRequest};
use player::installed::{discover_players, search_dirs, InstalledPlayer};
use player::ipc::{
    anime4k_shader_paths, PlaybackContext, PlaybackStart, PlaybackStatus, PlayerSession,
};
use player::{is_mostly_watched, QualityProfile};
use settings::{LanguagePreferences, OrientationPreference, ThemePreferences};
use sync::{PullOutcome, SyncOutcome};
use tracking::anilist::{
    AniListClient, MediaDetail, MediaSummary, SearchFilters, TrackingError, Viewer,
};
use tracking::mal::MalClient;
use updates::{
    mark_release_seen as store_seen_version, UpdateChecker, UpdateInfo, UpdatePreferences,
    RELEASES_URL,
};

/// Nombre visible de la aplicación.
pub const APP_NAME: &str = "Kiseki Anime";

/// Clave de SQLite donde se guarda el perfil de calidad visual.
const PLAYBACK_PROFILE_SETTING: &str = "playback_profile";

/// Clave de SQLite donde se guarda la ruta del reproductor externo.
const EXTERNAL_PLAYER_SETTING: &str = "external_player_path";

/// Clave de SQLite donde se guarda el modo ventana sin bordes.
const BORDERLESS_SETTING: &str = "playback_borderless";

/// Clave de SQLite donde se guarda el script de VapourSynth opcional.
const VAPOURSYNTH_SETTING: &str = "vapoursynth_script";

/// Clave de SQLite donde se guarda el tamaño de ventana del motor.
const WINDOW_SIZE_SETTING: &str = "playback_window_size";

/// Tamaños de ventana válidos para los escaladores externos.
const WINDOW_SIZES: [&str; 5] = ["native", "720p", "1080p", "1440p", "2160p"];

/// Versión del backend, tomada del manifiesto de Cargo.
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Tiempo máximo que se espera la respuesta del navegador en el login.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(180);

/// Espera inicial antes del primer reintento automático de la cola.
const SYNC_RETRY_DELAY: Duration = Duration::from_secs(5);

/// Intervalo entre reintentos automáticos de la cola pendiente.
const SYNC_RETRY_INTERVAL: Duration = Duration::from_secs(300);

/// Espera inicial antes de la primera comprobación de copias automáticas.
const BACKUP_START_DELAY: Duration = Duration::from_secs(15);

/// Intervalo entre comprobaciones de copias automáticas.
const BACKUP_CHECK_INTERVAL: Duration = Duration::from_secs(3600);

/// Estado compartido de la aplicación.
pub struct AppState {
    db: Arc<Mutex<Database>>,
    player: Mutex<Option<PlayerSession>>,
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

/// Ejecuta una operación de red de una extensión instalada sin retener SQLite.
async fn extension_call<T, F>(
    database: Arc<Mutex<Database>>,
    extension_id: String,
    call: F,
) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&HttpExtension) -> Result<T, extensions::ExtensionError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || {
        let extension = {
            let database = database
                .lock()
                .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

            installed_extension(&database, &extension_id).map_err(|error| error.to_string())?
        };

        call(&extension).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

fn anilist_oauth(database: &Database) -> Result<AniListOAuth, auth::AuthError> {
    let credentials = credentials::effective(database, PROVIDER_ANILIST)
        .map_err(|_| auth::AuthError::MissingConfig("ANILIST_CLIENT_ID"))?
        .ok_or(auth::AuthError::MissingConfig("ANILIST_CLIENT_SECRET"))?;

    AniListOAuth::new(
        credentials.client_id,
        credentials.client_secret,
        credentials.redirect_uri,
    )
}

fn mal_oauth(database: &Database) -> Result<MalOAuth, auth::AuthError> {
    let credentials = credentials::effective(database, PROVIDER_MAL)
        .map_err(|_| auth::AuthError::MissingConfig("MAL_CLIENT_ID"))?
        .ok_or(auth::AuthError::MissingConfig("MAL_CLIENT_SECRET"))?;

    MalOAuth::new(
        credentials.client_id,
        credentials.client_secret,
        credentials.redirect_uri,
    )
}

fn lock_db(state: &AppState) -> Result<std::sync::MutexGuard<'_, Database>, String> {
    state
        .db
        .lock()
        .map_err(|_| "el estado de la base de datos está bloqueado".to_string())
}

fn status(database: &Database, provider: &str, configured: bool) -> Result<AuthStatus, String> {
    let token = database
        .get_token(provider)
        .map_err(|error| error.to_string())?;

    Ok(AuthStatus {
        configured,
        connected: token.is_some(),
        expires_at: token.map(|stored| stored.expires_at),
    })
}

/// Vacía la cola pendiente de AniList sin volver a encolar el progreso local.
fn flush_pending(database: &Database) -> Result<SyncOutcome, String> {
    let oauth = anilist_oauth(database).ok();

    sync::push_pending(database, oauth.as_ref(), &AniListClient::new())
        .map_err(|error| error.to_string())
}

/// Vacía la cola pendiente de MyAnimeList sin volver a encolar el progreso local.
fn flush_mal_pending(database: &Database) -> Result<SyncOutcome, String> {
    let oauth = mal_oauth(database).ok();

    sync::push_mal_pending(database, oauth.as_ref(), &MalClient::new())
        .map_err(|error| error.to_string())
}

/// Reintenta la cola pendiente del proveedor indicado.
fn flush_provider(database: &Database, provider: &str) -> Result<SyncOutcome, String> {
    match provider {
        PROVIDER_MAL => flush_mal_pending(database),
        _ => flush_pending(database),
    }
}

/// Reintenta las colas pendientes en segundo plano al arrancar y cada cinco minutos.
///
/// Solo actúa si hay sesión y cambios sin enviar, de modo que la app no hace
/// peticiones de red cuando no hay nada que sincronizar.
fn spawn_automatic_backups(handle: tauri::AppHandle) {
    let _ = std::thread::spawn(move || {
        std::thread::sleep(BACKUP_START_DELAY);

        loop {
            if let Ok(directory) = handle.path().app_data_dir() {
                let state = handle.state::<AppState>();

                if let Ok(database) = lock_db(&state) {
                    let _ = automatic_backup(&database, directory.join("backups"));
                };
            }

            std::thread::sleep(BACKUP_CHECK_INTERVAL);
        }
    });
}

fn spawn_automatic_sync(handle: tauri::AppHandle) {
    let _ = std::thread::spawn(move || {
        std::thread::sleep(SYNC_RETRY_DELAY);

        loop {
            {
                let state = handle.state::<AppState>();

                if let Ok(database) = lock_db(&state) {
                    for provider in [PROVIDER_ANILIST, PROVIDER_MAL] {
                        let connected = database.get_token(provider).ok().flatten().is_some();
                        let pending = database.pending_sync_count(provider).unwrap_or(0);

                        if connected && pending > 0 {
                            let _ = flush_provider(&database, provider);
                        }
                    }
                };
            }

            std::thread::sleep(SYNC_RETRY_INTERVAL);
        }
    });
}

/// Catálogo de anime en emisión, ordenado por popularidad.
#[tauri::command]
async fn anilist_trending() -> Result<Vec<MediaSummary>, String> {
    tauri::async_runtime::spawn_blocking(|| AniListClient::new().trending())
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Busca anime en el catálogo público con filtros opcionales.
#[tauri::command]
async fn anilist_search(filters: SearchFilters) -> Result<Vec<MediaSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || AniListClient::new().search(&filters))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Ficha de un anime concreto del catálogo público.
#[tauri::command]
async fn anime_detail(anime_id: i64) -> Result<MediaDetail, String> {
    tauri::async_runtime::spawn_blocking(move || AniListClient::new().detail(anime_id))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Devuelve el estado de la conexión con AniList.
#[tauri::command]
fn anilist_auth_status(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let database = lock_db(&state)?;
    status(
        &database,
        PROVIDER_ANILIST,
        anilist_oauth(&database).is_ok(),
    )
}

/// Inicia el flujo OAuth2 de AniList y guarda el token obtenido.
#[tauri::command]
async fn anilist_connect(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let oauth = {
        let database = lock_db(&state)?;
        anilist_oauth(&database).map_err(|error| error.to_string())?
    };

    let token = tauri::async_runtime::spawn_blocking(move || auth::connect(&oauth, LOGIN_TIMEOUT))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;

    let database = lock_db(&state)?;
    database
        .save_token(&token.to_stored(PROVIDER_ANILIST))
        .map_err(|error| error.to_string())?;

    status(&database, PROVIDER_ANILIST, true)
}

/// Devuelve la cuenta de AniList conectada, si la hay.
#[tauri::command]
async fn anilist_viewer(state: State<'_, AppState>) -> Result<Option<Viewer>, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        let oauth = anilist_oauth(&database).ok();

        match tracking::anilist::connected_viewer(&database, oauth.as_ref(), &AniListClient::new())
        {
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

        let oauth = anilist_oauth(&database).ok();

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

        let oauth = anilist_oauth(&database).ok();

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

/// Guarda el episodio visto y lo encola para los proveedores conectados.
fn record_progress(
    database: &Database,
    anime_id: i64,
    title: &str,
    episode: i64,
    total_episodes: Option<i64>,
) -> Result<AnimeProgress, String> {
    let progress = database
        .record_watched_episode(anime_id, title, episode, total_episodes)
        .map_err(|error| error.to_string())?;

    for provider in [PROVIDER_ANILIST, PROVIDER_MAL] {
        let connected = database
            .get_token(provider)
            .map_err(|error| error.to_string())?
            .is_some();

        if connected {
            database
                .enqueue_sync(
                    provider,
                    progress.anime_id,
                    progress.episode,
                    progress.status,
                )
                .map_err(|error| error.to_string())?;
        }
    }

    Ok(progress)
}

/// Marca como visto hasta un episodio y encola el cambio para los proveedores conectados.
#[tauri::command]
fn record_episode(
    state: State<'_, AppState>,
    anime_id: i64,
    title: String,
    episode: i64,
    total_episodes: Option<i64>,
) -> Result<AnimeProgress, String> {
    let database = lock_db(&state)?;

    record_progress(&database, anime_id, &title, episode, total_episodes)
}

/// Cada cuánto se guarda el segundo actual mientras se reproduce.
const POSITION_SAVE_INTERVAL: Duration = Duration::from_secs(5);

/// Vigila una sesión: guarda la posición cada pocos segundos y marca el
/// episodio cuando la posición llega al 85 %.
///
/// Avisa a la interfaz con [`PROGRESS_SAVED_EVENT`] solo después de que el
/// guardado haya funcionado, para que la biblioteca se refresque con el dato
/// ya persistido.
fn spawn_completion_watcher(
    app: tauri::AppHandle,
    database: Arc<Mutex<Database>>,
    status: Arc<Mutex<PlaybackStatus>>,
    context: PlaybackContext,
) {
    let _ = std::thread::spawn(move || {
        let mut recorded = false;
        let mut last_saved_at = Instant::now();
        let mut saved_seconds: Option<i64> = None;

        let save_position = |seconds: i64| {
            if let Ok(database) = database.lock() {
                let _ = database.save_playback_position(context.anime_id, context.episode, seconds);
            }
        };

        loop {
            std::thread::sleep(Duration::from_secs(1));

            let Ok(current) = status.lock().map(|status| status.clone()) else {
                return;
            };

            let seconds = current.position.max(0.0) as i64;
            let can_save = !recorded && seconds > 0;

            if can_save && last_saved_at.elapsed() >= POSITION_SAVE_INTERVAL {
                save_position(seconds);
                saved_seconds = Some(seconds);
                last_saved_at = Instant::now();
            }

            if !recorded && is_mostly_watched(current.position, current.duration) {
                recorded = true;

                if let Ok(database) = database.lock() {
                    if let Ok(progress) = record_progress(
                        &database,
                        context.anime_id,
                        &context.title,
                        context.episode,
                        context.total_episodes,
                    ) {
                        let _ = app.emit(PROGRESS_SAVED_EVENT, progress);
                    }
                }
            }

            if !current.active {
                if can_save && saved_seconds != Some(seconds) {
                    save_position(seconds);
                }

                return;
            }
        }
    });
}

/// Evento con el que el backend avisa de un episodio guardado automáticamente.
const PROGRESS_SAVED_EVENT: &str = "kiseki:progress-saved";

/// Libera la sesión cuando mpv ya cerró su archivo.
fn clear_finished_session(slot: &mut Option<PlayerSession>) {
    if slot
        .as_ref()
        .is_some_and(|session| !session.status().active)
    {
        *slot = None;
    }
}

/// Elimina el token de AniList del equipo.
#[tauri::command]
fn anilist_disconnect(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let database = lock_db(&state)?;
    database
        .delete_token(PROVIDER_ANILIST)
        .map_err(|error| error.to_string())?;

    status(
        &database,
        PROVIDER_ANILIST,
        anilist_oauth(&database).is_ok(),
    )
}

/// Devuelve el estado de la conexión con MyAnimeList.
#[tauri::command]
fn mal_auth_status(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let database = lock_db(&state)?;
    status(&database, PROVIDER_MAL, mal_oauth(&database).is_ok())
}

/// Inicia el flujo OAuth2 de MyAnimeList y guarda el token obtenido.
#[tauri::command]
async fn mal_connect(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let oauth = {
        let database = lock_db(&state)?;
        mal_oauth(&database).map_err(|error| error.to_string())?
    };

    let token =
        tauri::async_runtime::spawn_blocking(move || auth::mal::connect(&oauth, LOGIN_TIMEOUT))
            .await
            .map_err(|error| error.to_string())?
            .map_err(|error| error.to_string())?;

    let database = lock_db(&state)?;
    database
        .save_token(&token.to_stored(PROVIDER_MAL))
        .map_err(|error| error.to_string())?;

    status(&database, PROVIDER_MAL, true)
}

/// Devuelve la cuenta de MyAnimeList conectada, si la hay.
#[tauri::command]
async fn mal_viewer(state: State<'_, AppState>) -> Result<Option<Viewer>, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        let oauth = mal_oauth(&database).ok();

        match tracking::mal::connected_viewer(&database, oauth.as_ref(), &MalClient::new()) {
            Ok(viewer) => Ok(Some(Viewer {
                id: viewer.id,
                name: viewer.name,
                avatar_url: viewer.avatar_url,
            })),
            Err(TrackingError::NotConnected) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Encola el progreso local y lo envía a MyAnimeList.
#[tauri::command]
async fn mal_sync_progress(state: State<'_, AppState>) -> Result<SyncOutcome, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        database
            .enqueue_local_progress(PROVIDER_MAL)
            .map_err(|error| error.to_string())?;

        let oauth = mal_oauth(&database).ok();

        sync::push_mal_pending(&database, oauth.as_ref(), &MalClient::new())
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Importa la biblioteca de MyAnimeList al progreso local.
#[tauri::command]
async fn mal_pull_list(state: State<'_, AppState>) -> Result<PullOutcome, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        let oauth = mal_oauth(&database).ok();

        sync::pull_mal_library(&database, oauth.as_ref(), &MalClient::new())
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Reintenta los cambios pendientes de MyAnimeList sin volver a encolar el progreso.
#[tauri::command]
async fn mal_retry_sync(state: State<'_, AppState>) -> Result<SyncOutcome, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        flush_mal_pending(&database)
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Número de cambios locales pendientes de enviar a MyAnimeList.
#[tauri::command]
fn mal_pending_sync(state: State<'_, AppState>) -> Result<i64, String> {
    let database = lock_db(&state)?;

    database
        .pending_sync_count(PROVIDER_MAL)
        .map_err(|error| error.to_string())
}

/// Elimina el token de MyAnimeList del equipo.
#[tauri::command]
fn mal_disconnect(state: State<'_, AppState>) -> Result<AuthStatus, String> {
    let database = lock_db(&state)?;
    database
        .delete_token(PROVIDER_MAL)
        .map_err(|error| error.to_string())?;

    status(&database, PROVIDER_MAL, mal_oauth(&database).is_ok())
}

/// Perfil de calidad visual guardado, o el recomendado por defecto.
#[tauri::command]
fn playback_profile(state: State<'_, AppState>) -> Result<QualityProfile, String> {
    let database = lock_db(&state)?;
    let stored = database
        .get_setting(PLAYBACK_PROFILE_SETTING)
        .map_err(|error| error.to_string())?;

    Ok(stored
        .as_deref()
        .and_then(QualityProfile::parse)
        .unwrap_or_default())
}

/// Guarda el perfil de calidad visual elegido por el usuario.
#[tauri::command]
fn set_playback_profile(
    state: State<'_, AppState>,
    profile: QualityProfile,
) -> Result<QualityProfile, String> {
    let database = lock_db(&state)?;

    database
        .set_setting(PLAYBACK_PROFILE_SETTING, profile.setting_value())
        .map_err(|error| error.to_string())?;

    Ok(profile)
}

/// Indica si mpv debe abrirse sin decoración de ventana.
#[tauri::command]
fn playback_borderless(state: State<'_, AppState>) -> Result<bool, String> {
    let database = lock_db(&state)?;
    let stored = database
        .get_setting(BORDERLESS_SETTING)
        .map_err(|error| error.to_string())?;

    Ok(stored.as_deref() == Some("true"))
}

/// Guarda el modo ventana sin bordes.
#[tauri::command]
fn set_playback_borderless(state: State<'_, AppState>, enabled: bool) -> Result<bool, String> {
    let database = lock_db(&state)?;

    database
        .set_setting(BORDERLESS_SETTING, if enabled { "true" } else { "false" })
        .map_err(|error| error.to_string())?;

    Ok(enabled)
}

/// Tamaño de ventana del motor para los escaladores externos.
#[tauri::command]
fn playback_window_size(state: State<'_, AppState>) -> Result<String, String> {
    let database = lock_db(&state)?;
    let stored = database
        .get_setting(WINDOW_SIZE_SETTING)
        .map_err(|error| error.to_string())?;

    Ok(stored
        .filter(|size| WINDOW_SIZES.contains(&size.as_str()))
        .unwrap_or_else(|| "native".to_string()))
}

/// Guarda el tamaño de ventana del motor.
#[tauri::command]
fn set_playback_window_size(state: State<'_, AppState>, size: String) -> Result<String, String> {
    if !WINDOW_SIZES.contains(&size.as_str()) {
        return Err(format!("Tamaño de ventana desconocido: {size}"));
    }

    let database = lock_db(&state)?;

    database
        .set_setting(WINDOW_SIZE_SETTING, &size)
        .map_err(|error| error.to_string())?;

    Ok(size)
}

/// Script de VapourSynth guardado para el perfil Experimental (IA).
#[tauri::command]
fn vapoursynth_script(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let database = lock_db(&state)?;

    database
        .get_setting(VAPOURSYNTH_SETTING)
        .map_err(|error| error.to_string())
}

/// Guarda un script `.vpy` existente; una ruta vacía lo elimina.
#[tauri::command]
fn set_vapoursynth_script(
    state: State<'_, AppState>,
    path: String,
) -> Result<Option<String>, String> {
    let database = lock_db(&state)?;
    let trimmed = path.trim();

    if trimmed.is_empty() {
        database
            .delete_setting(VAPOURSYNTH_SETTING)
            .map_err(|error| error.to_string())?;

        return Ok(None);
    }

    let candidate = PathBuf::from(trimmed);

    if candidate
        .extension()
        .is_none_or(|extension| extension != "vpy")
    {
        return Err("El script de VapourSynth debe ser un archivo .vpy".to_string());
    }

    if !candidate.is_file() {
        return Err(format!("No existe el script: {trimmed}"));
    }

    database
        .set_setting(VAPOURSYNTH_SETTING, trimmed)
        .map_err(|error| error.to_string())?;

    Ok(Some(trimmed.to_string()))
}

/// Orientación preferida de la pantalla en móvil.
#[tauri::command]
fn orientation_preference(state: State<'_, AppState>) -> Result<OrientationPreference, String> {
    let database = lock_db(&state)?;

    OrientationPreference::load(&database).map_err(|error| error.to_string())
}

/// Guarda la orientación elegida para la pantalla móvil.
#[tauri::command]
fn set_orientation_preference(
    state: State<'_, AppState>,
    preference: OrientationPreference,
) -> Result<OrientationPreference, String> {
    let database = lock_db(&state)?;

    preference
        .save(&database)
        .map_err(|error| error.to_string())
}

/// Preferencias de audio y subtítulos guardadas.
#[tauri::command]
fn language_preferences(state: State<'_, AppState>) -> Result<LanguagePreferences, String> {
    let database = lock_db(&state)?;

    LanguagePreferences::load(&database).map_err(|error| error.to_string())
}

/// Guarda los idiomas de audio y subtítulos elegidos.
#[tauri::command]
fn set_language_preferences(
    state: State<'_, AppState>,
    preferences: LanguagePreferences,
) -> Result<LanguagePreferences, String> {
    let database = lock_db(&state)?;

    preferences
        .save(&database)
        .map_err(|error| error.to_string())
}

/// Tema y color de acento guardados por el usuario.
#[tauri::command]
fn theme_preferences(state: State<'_, AppState>) -> Result<ThemePreferences, String> {
    let database = lock_db(&state)?;

    ThemePreferences::load(&database).map_err(|error| error.to_string())
}

/// Guarda el tema y el color de acento elegidos.
#[tauri::command]
fn set_theme_preferences(
    state: State<'_, AppState>,
    preferences: ThemePreferences,
) -> Result<ThemePreferences, String> {
    let database = lock_db(&state)?;

    preferences
        .save(&database)
        .map_err(|error| error.to_string())
}

/// Preferencias de actualizaciones guardadas.
#[tauri::command]
fn update_preferences(state: State<'_, AppState>) -> Result<UpdatePreferences, String> {
    let database = lock_db(&state)?;

    UpdatePreferences::load(&database).map_err(|error| error.to_string())
}

/// Guarda las opciones de comprobación de actualizaciones.
#[tauri::command]
fn set_update_preferences(
    state: State<'_, AppState>,
    preferences: UpdatePreferences,
) -> Result<UpdatePreferences, String> {
    let database = lock_db(&state)?;

    preferences
        .save(&database)
        .map_err(|error| error.to_string())
}

/// Consulta la última release publicada en GitHub.
#[tauri::command]
async fn check_for_updates() -> Result<Option<UpdateInfo>, String> {
    tauri::async_runtime::spawn_blocking(move || UpdateChecker::new().check(APP_VERSION))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}

/// Marca una versión como vista para no repetir sus novedades.
#[tauri::command]
fn mark_release_seen(state: State<'_, AppState>, version: String) -> Result<(), String> {
    let database = lock_db(&state)?;

    store_seen_version(&database, &version).map_err(|error| error.to_string())
}

/// Abre la última release en el navegador del sistema.
#[tauri::command]
fn open_release_page() -> Result<(), String> {
    open::that(RELEASES_URL).map_err(|error| error.to_string())
}

/// Credenciales OAuth guardadas de un proveedor, sin el secreto.
#[tauri::command]
fn tracking_credentials(
    state: State<'_, AppState>,
    provider: String,
) -> Result<CredentialView, String> {
    let database = lock_db(&state)?;

    credentials::view(&database, &provider).map_err(|error| error.to_string())
}

/// Guarda las credenciales de un proveedor y descarta el token si cambian.
#[tauri::command]
fn set_tracking_credentials(
    state: State<'_, AppState>,
    provider: String,
    input: CredentialInput,
) -> Result<CredentialView, String> {
    let database = lock_db(&state)?;
    let previous = credentials::view(&database, &provider).map_err(|error| error.to_string())?;
    let saved =
        credentials::save(&database, &provider, input).map_err(|error| error.to_string())?;

    if previous.client_id != saved.client_id {
        database
            .delete_token(&provider)
            .map_err(|error| error.to_string())?;
    }

    Ok(saved)
}

/// Busca títulos dentro de una extensión activa.
#[tauri::command]
async fn extension_search(
    state: State<'_, AppState>,
    extension_id: String,
    query: String,
    language: String,
) -> Result<Vec<SearchResultItem>, String> {
    extension_call(Arc::clone(&state.db), extension_id, move |extension| {
        extension.search(&SearchQuery { query, language })
    })
    .await
}

/// Lista los episodios de un título dentro de una extensión activa.
#[tauri::command]
async fn extension_episodes(
    state: State<'_, AppState>,
    extension_id: String,
    anime_id: String,
    language: String,
) -> Result<Vec<EpisodeSummary>, String> {
    extension_call(Arc::clone(&state.db), extension_id, move |extension| {
        extension.episodes(&AnimeRequest { anime_id, language })
    })
    .await
}

/// Resuelve las fuentes de reproducción de un episodio de una extensión.
#[tauri::command]
async fn extension_stream_sources(
    state: State<'_, AppState>,
    extension_id: String,
    anime_id: String,
    episode: u32,
    audio_language: String,
    subtitle_languages: Vec<String>,
) -> Result<Vec<StreamSource>, String> {
    extension_call(Arc::clone(&state.db), extension_id, move |extension| {
        extension.stream_sources(&StreamRequest {
            anime_id,
            episode,
            audio_language,
            subtitle_languages,
        })
    })
    .await
}

/// Escribe una copia de seguridad de ajustes, progreso y extensiones.
#[tauri::command]
fn backup_export(state: State<'_, AppState>, path: String) -> Result<BackupSummary, String> {
    let database = lock_db(&state)?;

    export_backup(&database, &path).map_err(|error| error.to_string())
}

/// Fusiona una copia de seguridad con los datos actuales.
#[tauri::command]
fn backup_import(state: State<'_, AppState>, path: String) -> Result<BackupSummary, String> {
    let database = lock_db(&state)?;

    import_backup(&database, &path).map_err(|error| error.to_string())
}

/// Indica si las copias automáticas están activas.
#[tauri::command]
fn automatic_backup_enabled(state: State<'_, AppState>) -> Result<bool, String> {
    let database = lock_db(&state)?;

    automatic_backups_enabled(&database).map_err(|error| error.to_string())
}

/// Activa o desactiva las copias automáticas diarias.
#[tauri::command]
fn set_automatic_backup_enabled(state: State<'_, AppState>, enabled: bool) -> Result<bool, String> {
    let database = lock_db(&state)?;

    database
        .set_setting(
            AUTOMATIC_BACKUP_SETTING,
            if enabled { "true" } else { "false" },
        )
        .map_err(|error| error.to_string())?;

    Ok(enabled)
}

/// Ruta configurada del reproductor externo, si la hay.
#[tauri::command]
fn external_player_path(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let database = lock_db(&state)?;

    database
        .get_setting(EXTERNAL_PLAYER_SETTING)
        .map_err(|error| error.to_string())
}

/// Guarda la ruta del reproductor externo; una ruta vacía la elimina.
#[tauri::command]
fn set_external_player_path(
    state: State<'_, AppState>,
    path: String,
) -> Result<Option<String>, String> {
    let database = lock_db(&state)?;
    let trimmed = path.trim();

    if trimmed.is_empty() {
        database
            .delete_setting(EXTERNAL_PLAYER_SETTING)
            .map_err(|error| error.to_string())?;

        return Ok(None);
    }

    database
        .set_setting(EXTERNAL_PLAYER_SETTING, trimmed)
        .map_err(|error| error.to_string())?;

    Ok(Some(trimmed.to_string()))
}

/// Reproductores compatibles con mpv detectados en el sistema.
#[tauri::command]
fn detect_external_players() -> Vec<InstalledPlayer> {
    discover_players(&search_dirs())
}

/// Abre un medio en el reproductor externo indicado.
#[tauri::command]
fn external_player_launch(path: String, request: ExternalPlaybackRequest) -> Result<u32, String> {
    launch_external_player(&path, &request).map_err(|error| error.to_string())
}

/// Abre un medio en el selector de reproductores del sistema (Android).
#[tauri::command]
fn external_player_play_android(
    app: tauri::AppHandle,
    request: ExternalPlaybackRequest,
) -> Result<(), String> {
    mobile::play(&app, &request).map_err(|error| error.to_string())
}

/// Carpeta de shaders Anime4K, empaquetada con la app o en el árbol de desarrollo.
fn anime4k_shader_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    if let Ok(resources) = app.path().resource_dir() {
        let bundled = resources.join("shaders").join("anime4k");

        if bundled.is_dir() {
            return Some(bundled);
        }
    }

    let development = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("shaders")
        .join("anime4k");

    development.is_dir().then_some(development)
}

/// Arranca mpv controlado por IPC con el perfil y el episodio indicados.
#[tauri::command]
fn player_start(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    player: String,
    request: PlaybackStart,
) -> Result<PlaybackStatus, String> {
    let mut slot = state
        .player
        .lock()
        .map_err(|_| "el estado del reproductor está bloqueado".to_string())?;

    *slot = None;

    let shaders = anime4k_shader_dir(&app)
        .map(|directory| anime4k_shader_paths(&directory, request.profile))
        .unwrap_or_default();
    let vapoursynth = if request.profile == QualityProfile::ExperimentalAi {
        let database = lock_db(&state)?;
        database
            .get_setting(VAPOURSYNTH_SETTING)
            .map_err(|error| error.to_string())?
            .map(PathBuf::from)
    } else {
        None
    };

    let session = PlayerSession::start(&player, &request, &shaders, vapoursynth.as_deref())
        .map_err(|error| error.to_string())?;
    let status = session.status();

    if let Some(context) = request
        .context
        .clone()
        .filter(|context| context.anime_id > 0)
    {
        spawn_completion_watcher(app, Arc::clone(&state.db), session.status_handle(), context);
    }

    *slot = Some(session);

    Ok(status)
}

/// Estado en vivo de la sesión de mpv; inactivo si no hay ninguna.
#[tauri::command]
fn player_status(state: State<'_, AppState>) -> Result<PlaybackStatus, String> {
    let mut slot = state
        .player
        .lock()
        .map_err(|_| "el estado del reproductor está bloqueado".to_string())?;

    clear_finished_session(&mut slot);

    Ok(slot.as_ref().map(PlayerSession::status).unwrap_or_default())
}

/// Pausa o reanuda la reproducción en curso.
#[tauri::command]
fn player_set_paused(state: State<'_, AppState>, paused: bool) -> Result<PlaybackStatus, String> {
    let mut slot = state
        .player
        .lock()
        .map_err(|_| "el estado del reproductor está bloqueado".to_string())?;

    clear_finished_session(&mut slot);

    let Some(session) = slot.as_ref() else {
        return Ok(PlaybackStatus::default());
    };

    session
        .set_paused(paused)
        .map_err(|error| error.to_string())?;

    Ok(session.status())
}

/// Salta a un segundo concreto de la reproducción en curso.
#[tauri::command]
fn player_seek(state: State<'_, AppState>, seconds: f64) -> Result<PlaybackStatus, String> {
    let mut slot = state
        .player
        .lock()
        .map_err(|_| "el estado del reproductor está bloqueado".to_string())?;

    clear_finished_session(&mut slot);

    let Some(session) = slot.as_ref() else {
        return Ok(PlaybackStatus::default());
    };

    session.seek(seconds).map_err(|error| error.to_string())?;

    Ok(session.status())
}

/// Selecciona una pista de audio, subtítulos o vídeo de la sesión en curso.
#[tauri::command]
fn player_set_track(
    state: State<'_, AppState>,
    kind: String,
    id: Option<i64>,
) -> Result<PlaybackStatus, String> {
    let mut slot = state
        .player
        .lock()
        .map_err(|_| "el estado del reproductor está bloqueado".to_string())?;

    clear_finished_session(&mut slot);

    let Some(session) = slot.as_ref() else {
        return Ok(PlaybackStatus::default());
    };

    session
        .set_track(&kind, id)
        .map_err(|error| error.to_string())?;

    Ok(session.status())
}

/// Cierra la sesión de mpv y libera el reproductor.
#[tauri::command]
fn player_stop(state: State<'_, AppState>) -> Result<PlaybackStatus, String> {
    let mut slot = state
        .player
        .lock()
        .map_err(|_| "el estado del reproductor está bloqueado".to_string())?;

    *slot = None;

    Ok(PlaybackStatus::default())
}

/// Tramos de intro y outro de un episodio según AniSkip.
#[tauri::command]
async fn aniskip_skip_times(
    mal_id: u64,
    episode: u32,
    episode_length: Option<u32>,
) -> Result<Vec<SkipTime>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        AniSkipClient::new().skip_times(mal_id, episode, episode_length)
    })
    .await
    .map_err(|error| error.to_string())?
    .map_err(|error| error.to_string())
}

/// Lista las extensiones instaladas, activas o no.
#[tauri::command]
fn extensions_list(state: State<'_, AppState>) -> Result<Vec<InstalledExtension>, String> {
    let database = lock_db(&state)?;

    database
        .list_extensions()
        .map_err(|error| error.to_string())
}

/// Instala o actualiza una extensión desde su manifiesto remoto.
#[tauri::command]
async fn extension_install_url(
    state: State<'_, AppState>,
    url: String,
) -> Result<InstalledExtension, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        ManifestLoader::new()
            .install_url(&database, &url)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Instala o actualiza una extensión desde un manifiesto local.
#[tauri::command]
async fn extension_install_file(
    state: State<'_, AppState>,
    path: String,
) -> Result<InstalledExtension, String> {
    let database = Arc::clone(&state.db);

    tauri::async_runtime::spawn_blocking(move || {
        let database = database
            .lock()
            .map_err(|_| "el estado de la base de datos está bloqueado".to_string())?;

        ManifestLoader::new()
            .install_file(&database, &path)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Activa o desactiva una extensión instalada.
#[tauri::command]
fn extension_set_enabled(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<bool, String> {
    let database = lock_db(&state)?;

    database
        .set_extension_enabled(&id, enabled)
        .map_err(|error| error.to_string())
}

/// Elimina una extensión instalada.
#[tauri::command]
fn extension_remove(state: State<'_, AppState>, id: String) -> Result<bool, String> {
    let database = lock_db(&state)?;

    database
        .remove_extension(&id)
        .map_err(|error| error.to_string())
}

/// Arranca la aplicación de escritorio.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_dialog::init());

    #[cfg(target_os = "android")]
    let builder = builder.plugin(mobile::external_player_plugin());

    let result = builder
        .setup(|app| {
            let directory = app.path().app_data_dir()?;
            let database = Database::open(directory.join("kiseki.db"))?;

            app.manage(AppState {
                db: Arc::new(Mutex::new(database)),
                player: Mutex::new(None),
            });

            spawn_automatic_sync(app.handle().clone());
            spawn_automatic_backups(app.handle().clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            anilist_trending,
            anilist_search,
            anime_detail,
            anilist_auth_status,
            anilist_connect,
            anilist_viewer,
            anilist_sync_progress,
            anilist_retry_sync,
            anilist_pending_sync,
            anilist_pull_list,
            list_progress,
            record_episode,
            anilist_disconnect,
            mal_auth_status,
            mal_connect,
            mal_viewer,
            mal_sync_progress,
            mal_pull_list,
            mal_retry_sync,
            mal_pending_sync,
            mal_disconnect,
            playback_profile,
            set_playback_profile,
            playback_borderless,
            set_playback_borderless,
            vapoursynth_script,
            set_vapoursynth_script,
            playback_window_size,
            set_playback_window_size,
            orientation_preference,
            set_orientation_preference,
            language_preferences,
            set_language_preferences,
            theme_preferences,
            set_theme_preferences,
            update_preferences,
            set_update_preferences,
            check_for_updates,
            mark_release_seen,
            open_release_page,
            tracking_credentials,
            set_tracking_credentials,
            backup_export,
            backup_import,
            automatic_backup_enabled,
            set_automatic_backup_enabled,
            external_player_path,
            set_external_player_path,
            detect_external_players,
            external_player_launch,
            external_player_play_android,
            player_start,
            player_status,
            player_set_paused,
            player_seek,
            player_set_track,
            player_stop,
            aniskip_skip_times,
            extensions_list,
            extension_search,
            extension_episodes,
            extension_stream_sources,
            extension_install_url,
            extension_install_file,
            extension_set_enabled,
            extension_remove
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("error al iniciar la ventana de Kiseki Anime: {error}");
        std::process::exit(1);
    }
}
