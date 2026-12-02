//! Cliente GraphQL de AniList y gestión de la sesión guardada.
//!
//! El cliente usa el token persistido, renueva la sesión cuando el token ha
//! caducado (o cuando AniList responde 401) y devuelve datos ya tipados. La
//! sincronización del progreso se construye sobre esta misma capa.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::auth::{AniListOAuth, AuthError, PROVIDER_ANILIST};
use crate::db::{Database, DbError, MediaStatus, StoredToken};

/// Endpoint GraphQL oficial de AniList.
pub const ANILIST_GRAPHQL_URL: &str = "https://graphql.anilist.co";

const VIEWER_QUERY: &str = "query Viewer { Viewer { id name avatar { large } } }";

const LIBRARY_QUERY: &str = "query Library($userId: Int) { MediaListCollection(userId: $userId, type: ANIME) { lists { entries { mediaId progress status score updatedAt media { episodes title { userPreferred } } } } } }";

const SAVE_ENTRY_MUTATION: &str = "mutation SaveEntry($mediaId: Int, $progress: Int, $status: MediaListStatus) { SaveMediaListEntry(mediaId: $mediaId, progress: $progress, status: $status) { id } }";

/// Errores de la capa de sincronización.
#[derive(Debug, Error)]
pub enum TrackingError {
    /// No hay token guardado para AniList.
    #[error("no hay una cuenta de AniList conectada")]
    NotConnected,
    /// No se pudo renovar la sesión.
    #[error("la sesión de AniList ha caducado; vuelve a conectar la cuenta")]
    SessionExpired,
    /// Error al leer o escribir el token.
    #[error("error de persistencia del token: {0}")]
    Database(#[from] DbError),
    /// Fallo de red.
    #[error("error de red al contactar con AniList: {0}")]
    Network(String),
    /// AniList rechazó el token.
    #[error("AniList rechazó las credenciales de la sesión")]
    Unauthorized,
    /// AniList devolvió errores GraphQL.
    #[error("AniList devolvió un error: {0}")]
    GraphQl(String),
    /// La respuesta no tiene la forma esperada.
    #[error("respuesta inesperada de AniList: {0}")]
    InvalidResponse(String),
}

/// Entrada de la biblioteca del usuario ya normalizada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEntry {
    /// ID del anime en AniList.
    pub media_id: i64,
    /// Título preferido por el usuario.
    pub title: String,
    /// Episodios vistos según AniList.
    pub progress: i64,
    /// Total de episodios, si se conoce.
    pub total_episodes: Option<i64>,
    /// Estado de visionado normalizado.
    pub status: MediaStatus,
    /// Puntuación asignada por el usuario en el formato de su cuenta.
    pub score: Option<i64>,
    /// Instante (segundos UNIX) de la última modificación en AniList.
    pub updated_at: Option<i64>,
}

/// Traduce el estado de AniList al modelo local.
pub fn status_from_anilist(value: &str) -> Option<MediaStatus> {
    match value {
        "CURRENT" | "REPEATING" => Some(MediaStatus::Watching),
        "COMPLETED" => Some(MediaStatus::Completed),
        "PAUSED" => Some(MediaStatus::Paused),
        "DROPPED" => Some(MediaStatus::Dropped),
        "PLANNING" => Some(MediaStatus::Planning),
        _ => None,
    }
}

/// Cuenta autenticada en AniList.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Viewer {
    /// ID del usuario en AniList.
    pub id: i64,
    /// Nombre de usuario.
    pub name: String,
    /// Avatar, si el usuario tiene uno.
    pub avatar_url: Option<String>,
}

/// Cliente mínimo de la API GraphQL de AniList.
#[derive(Debug, Clone)]
pub struct AniListClient {
    endpoint: String,
    http: reqwest::blocking::Client,
}

impl Default for AniListClient {
    fn default() -> Self {
        Self::new()
    }
}

impl AniListClient {
    /// Cliente apuntando al endpoint oficial.
    pub fn new() -> Self {
        Self::with_endpoint(ANILIST_GRAPHQL_URL)
    }

    /// Cliente con un endpoint explícito (tests y proxies).
    pub fn with_endpoint(endpoint: impl Into<String>) -> Self {
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .unwrap_or_default();

        Self {
            endpoint: endpoint.into(),
            http,
        }
    }

    /// Devuelve la cuenta asociada al token.
    pub fn viewer(&self, access_token: &str) -> Result<Viewer, TrackingError> {
        let payload: ViewerPayload = self.query(access_token, VIEWER_QUERY)?;

        payload
            .viewer
            .map(|node| Viewer {
                id: node.id,
                name: node.name,
                avatar_url: node.avatar.and_then(|avatar| avatar.large),
            })
            .ok_or_else(|| TrackingError::InvalidResponse("falta el campo Viewer".to_string()))
    }

    /// Descarga la lista de anime del usuario autenticado.
    pub fn library(
        &self,
        access_token: &str,
        user_id: i64,
    ) -> Result<Vec<LibraryEntry>, TrackingError> {
        let payload: MediaListPayload = self.query_with_variables(
            access_token,
            LIBRARY_QUERY,
            serde_json::json!({ "userId": user_id }),
        )?;

        let collection = payload.collection.ok_or_else(|| {
            TrackingError::InvalidResponse("falta el campo MediaListCollection".to_string())
        })?;

        let mut entries = Vec::new();

        for group in collection.lists {
            for entry in group.entries {
                let Some(status) = status_from_anilist(&entry.status) else {
                    continue;
                };

                let total_episodes = entry.media.as_ref().and_then(|media| media.episodes);
                let title = entry
                    .media
                    .as_ref()
                    .and_then(|media| media.title.as_ref())
                    .and_then(|title| title.user_preferred.clone())
                    .filter(|value| !value.is_empty())
                    .unwrap_or_else(|| format!("Anime {}", entry.media_id));

                entries.push(LibraryEntry {
                    media_id: entry.media_id,
                    title,
                    progress: entry.progress.max(0),
                    total_episodes,
                    status,
                    score: entry.score.map(|score| score.clamp(0, 100)),
                    updated_at: entry.updated_at,
                });
            }
        }

        Ok(entries)
    }

    /// Envía el progreso de un anime a la lista del usuario.
    pub fn save_entry(
        &self,
        access_token: &str,
        media_id: i64,
        progress: i64,
        status: MediaStatus,
    ) -> Result<(), TrackingError> {
        let variables = serde_json::json!({
            "mediaId": media_id,
            "progress": progress,
            "status": anilist_status(status),
        });

        let payload: SaveEntryPayload =
            self.query_with_variables(access_token, SAVE_ENTRY_MUTATION, variables)?;

        payload.entry.map(|_| ()).ok_or_else(|| {
            TrackingError::InvalidResponse("falta el campo SaveMediaListEntry".to_string())
        })
    }

    fn query<T: for<'de> Deserialize<'de>>(
        &self,
        access_token: &str,
        query: &str,
    ) -> Result<T, TrackingError> {
        self.query_with_variables(access_token, query, serde_json::json!({}))
    }

    fn query_with_variables<T: for<'de> Deserialize<'de>>(
        &self,
        access_token: &str,
        query: &str,
        variables: serde_json::Value,
    ) -> Result<T, TrackingError> {
        let body = serde_json::json!({ "query": query, "variables": variables });

        let response = self
            .http
            .post(&self.endpoint)
            .header("Authorization", format!("Bearer {access_token}"))
            .json(&body)
            .send()
            .map_err(|error| TrackingError::Network(error.to_string()))?;

        if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            return Err(TrackingError::Unauthorized);
        }

        if !response.status().is_success() {
            let status = response.status();
            let detail = response.text().unwrap_or_default();
            return Err(TrackingError::GraphQl(format!("{status}: {detail}")));
        }

        let payload: GraphQlResponse<T> = response
            .json()
            .map_err(|error| TrackingError::InvalidResponse(error.to_string()))?;

        if let Some(error) = payload.errors.first() {
            return Err(TrackingError::GraphQl(error.message.clone()));
        }

        payload
            .data
            .ok_or_else(|| TrackingError::InvalidResponse("respuesta sin datos".to_string()))
    }
}

/// Recupera la cuenta conectada, renovando el token si hace falta.
pub fn connected_viewer(
    database: &Database,
    oauth: Option<&AniListOAuth>,
    client: &AniListClient,
) -> Result<Viewer, TrackingError> {
    let token = fresh_token(database, oauth)?;

    match client.viewer(&token.access_token) {
        Ok(viewer) => Ok(viewer),
        Err(TrackingError::Unauthorized) => {
            let renewed = refresh(database, oauth, &token)?;
            client.viewer(&renewed.access_token)
        }
        Err(error) => Err(error),
    }
}

/// Devuelve un token utilizable, renovándolo si ha caducado.
pub fn fresh_token(
    database: &Database,
    oauth: Option<&AniListOAuth>,
) -> Result<StoredToken, TrackingError> {
    let stored = database
        .get_token(PROVIDER_ANILIST)?
        .ok_or(TrackingError::NotConnected)?;

    if is_expired(&stored) {
        refresh(database, oauth, &stored)
    } else {
        Ok(stored)
    }
}

/// Renueva la sesión actual y persiste el token nuevo.
pub fn renew_session(
    database: &Database,
    oauth: Option<&AniListOAuth>,
    current: &StoredToken,
) -> Result<StoredToken, TrackingError> {
    refresh(database, oauth, current)
}

/// Traduce el estado local al enum `MediaListStatus` de AniList.
pub fn anilist_status(status: MediaStatus) -> &'static str {
    match status {
        MediaStatus::Watching => "CURRENT",
        MediaStatus::Completed => "COMPLETED",
        MediaStatus::Paused => "PAUSED",
        MediaStatus::Dropped => "DROPPED",
        MediaStatus::Planning => "PLANNING",
    }
}

fn is_expired(token: &StoredToken) -> bool {
    token.expires_at <= now_seconds()
}

fn refresh(
    database: &Database,
    oauth: Option<&AniListOAuth>,
    current: &StoredToken,
) -> Result<StoredToken, TrackingError> {
    let oauth = oauth.ok_or(TrackingError::SessionExpired)?;
    let refresh_token = current
        .refresh_token
        .as_deref()
        .ok_or(TrackingError::SessionExpired)?;

    match oauth.refresh(refresh_token) {
        Ok(tokens) => {
            let stored = tokens.to_stored(PROVIDER_ANILIST);
            database.save_token(&stored)?;
            Ok(stored)
        }
        Err(AuthError::Network(message)) => Err(TrackingError::Network(message)),
        Err(_) => Err(TrackingError::SessionExpired),
    }
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or_default()
}

#[derive(Debug, Deserialize)]
struct GraphQlResponse<T> {
    data: Option<T>,
    #[serde(default)]
    errors: Vec<GraphQlError>,
}

#[derive(Debug, Deserialize)]
struct GraphQlError {
    message: String,
}

#[derive(Debug, Deserialize)]
struct MediaListPayload {
    #[serde(rename = "MediaListCollection")]
    collection: Option<MediaListCollection>,
}

#[derive(Debug, Deserialize)]
struct MediaListCollection {
    #[serde(default)]
    lists: Vec<MediaListGroup>,
}

#[derive(Debug, Deserialize)]
struct MediaListGroup {
    #[serde(default)]
    entries: Vec<MediaListEntry>,
}

#[derive(Debug, Deserialize)]
struct MediaListEntry {
    #[serde(rename = "mediaId")]
    media_id: i64,
    #[serde(default)]
    progress: i64,
    #[serde(default)]
    status: String,
    #[serde(default)]
    score: Option<i64>,
    #[serde(rename = "updatedAt", default)]
    updated_at: Option<i64>,
    #[serde(default)]
    media: Option<MediaNode>,
}

#[derive(Debug, Deserialize)]
struct MediaNode {
    #[serde(default)]
    episodes: Option<i64>,
    #[serde(default)]
    title: Option<MediaTitle>,
}

#[derive(Debug, Deserialize)]
struct MediaTitle {
    #[serde(rename = "userPreferred", default)]
    user_preferred: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SaveEntryPayload {
    #[serde(rename = "SaveMediaListEntry")]
    entry: Option<SavedEntry>,
}

#[derive(Debug, Deserialize)]
struct SavedEntry {}

#[derive(Debug, Deserialize)]
struct ViewerPayload {
    #[serde(rename = "Viewer")]
    viewer: Option<ViewerNode>,
}

#[derive(Debug, Deserialize)]
struct ViewerNode {
    id: i64,
    name: String,
    #[serde(default)]
    avatar: Option<Avatar>,
}

#[derive(Debug, Deserialize)]
struct Avatar {
    #[serde(default)]
    large: Option<String>,
}
