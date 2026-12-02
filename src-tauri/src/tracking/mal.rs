//! Cliente REST de la API v2 de MyAnimeList.
//!
//! Igual que el cliente de AniList, renueva la sesión cuando el token ha
//! caducado o cuando la API responde 401, y devuelve datos ya normalizados al
//! modelo local. La biblioteca se descarga en una sola página de 1000 títulos,
//! que es el máximo que acepta la API.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::auth::mal::{MalOAuth, PROVIDER_MAL};
use crate::auth::AuthError;
use crate::db::{Database, MediaStatus, StoredToken};

use super::{is_expired, seconds_from_iso8601, stored_token, TrackingError};

/// Endpoint oficial de la API v2.
pub const MAL_API_URL: &str = "https://api.myanimelist.net/v2";

const LIST_FIELDS: &str = "list_status";

/// Cuenta autenticada en MyAnimeList.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MalViewer {
    /// ID del usuario en MAL.
    pub id: i64,
    /// Nombre de usuario.
    pub name: String,
    /// Avatar, si el usuario tiene uno.
    pub avatar_url: Option<String>,
}

/// Entrada de la biblioteca de MAL ya normalizada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEntry {
    /// ID del anime en MAL.
    pub media_id: i64,
    /// Título.
    pub title: String,
    /// Episodios vistos según MAL.
    pub progress: i64,
    /// Total de episodios, si se conoce.
    pub total_episodes: Option<i64>,
    /// Estado de visionado normalizado.
    pub status: MediaStatus,
    /// Puntuación del usuario (1-10), si la ha asignado.
    pub score: Option<i64>,
    /// Instante (segundos UNIX) de la última modificación en MAL.
    pub updated_at: Option<i64>,
}

/// Traduce el estado de MAL al modelo local.
pub fn status_from_mal(value: &str) -> Option<MediaStatus> {
    match value {
        "watching" => Some(MediaStatus::Watching),
        "completed" => Some(MediaStatus::Completed),
        "on_hold" => Some(MediaStatus::Paused),
        "dropped" => Some(MediaStatus::Dropped),
        "plan_to_watch" => Some(MediaStatus::Planning),
        _ => None,
    }
}

/// Traduce el estado local al enum de MAL.
pub fn mal_status(status: MediaStatus) -> &'static str {
    match status {
        MediaStatus::Watching => "watching",
        MediaStatus::Completed => "completed",
        MediaStatus::Paused => "on_hold",
        MediaStatus::Dropped => "dropped",
        MediaStatus::Planning => "plan_to_watch",
    }
}

/// Cliente mínimo de la API v2 de MyAnimeList.
#[derive(Debug, Clone)]
pub struct MalClient {
    endpoint: String,
    http: reqwest::blocking::Client,
}

impl Default for MalClient {
    fn default() -> Self {
        Self::new()
    }
}

impl MalClient {
    /// Cliente apuntando al endpoint oficial.
    pub fn new() -> Self {
        Self::with_endpoint(MAL_API_URL)
    }

    /// Cliente con un endpoint explícito (tests y proxies).
    pub fn with_endpoint(endpoint: impl Into<String>) -> Self {
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .unwrap_or_default();

        Self {
            endpoint: endpoint.into().trim_end_matches('/').to_string(),
            http,
        }
    }

    /// Devuelve la cuenta asociada al token.
    pub fn viewer(&self, access_token: &str) -> Result<MalViewer, TrackingError> {
        let payload: UserPayload = self.get(access_token, "/users/@me")?;

        Ok(MalViewer {
            id: payload.id,
            name: payload.name,
            avatar_url: payload.picture,
        })
    }

    /// Descarga la lista de anime del usuario autenticado.
    pub fn library(&self, access_token: &str) -> Result<Vec<LibraryEntry>, TrackingError> {
        let path = format!("/users/@me/animelist?fields={LIST_FIELDS}&limit=1000&nsfw=true");
        let payload: ListPayload = self.get(access_token, &path)?;

        let mut entries = Vec::new();

        for item in payload.data {
            let Some(list_status) = item.list_status else {
                continue;
            };

            let Some(status) = status_from_mal(&list_status.status) else {
                continue;
            };

            let title = if item.node.title.is_empty() {
                format!("Anime {}", item.node.id)
            } else {
                item.node.title
            };

            entries.push(LibraryEntry {
                media_id: item.node.id,
                title,
                progress: list_status.num_episodes_watched.max(0),
                total_episodes: item.node.num_episodes,
                status,
                score: (list_status.score > 0).then(|| list_status.score.clamp(0, 100)),
                updated_at: list_status
                    .updated_at
                    .as_deref()
                    .and_then(seconds_from_iso8601),
            });
        }

        Ok(entries)
    }

    /// Envía el progreso de un anime a la lista del usuario.
    ///
    /// No se envía la puntuación: un valor a 0 la borraría en MAL, así que se
    /// conserva la que el usuario ya tuviera asignada.
    pub fn save_entry(
        &self,
        access_token: &str,
        media_id: i64,
        progress: i64,
        status: MediaStatus,
    ) -> Result<(), TrackingError> {
        let mut encoder = url::form_urlencoded::Serializer::new(String::new());
        encoder.append_pair("status", mal_status(status));
        encoder.append_pair("num_watched_episodes", &progress.to_string());

        let response = self
            .http
            .patch(format!("{}/anime/{media_id}/my_list_status", self.endpoint))
            .header("Authorization", format!("Bearer {access_token}"))
            .header("Accept", "application/json")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(encoder.finish())
            .send()
            .map_err(|error| TrackingError::Network(error.to_string()))?;

        self.check(response).map(|_| ())
    }

    fn get<T: for<'de> Deserialize<'de>>(
        &self,
        access_token: &str,
        path: &str,
    ) -> Result<T, TrackingError> {
        let response = self
            .http
            .get(format!("{}{}", self.endpoint, path))
            .header("Authorization", format!("Bearer {access_token}"))
            .header("Accept", "application/json")
            .send()
            .map_err(|error| TrackingError::Network(error.to_string()))?;

        self.check(response)?
            .json()
            .map_err(|error| TrackingError::InvalidResponse(error.to_string()))
    }

    fn check(
        &self,
        response: reqwest::blocking::Response,
    ) -> Result<reqwest::blocking::Response, TrackingError> {
        let status = response.status();

        if status == reqwest::StatusCode::UNAUTHORIZED {
            return Err(TrackingError::Unauthorized);
        }

        if !status.is_success() {
            let detail = response.text().unwrap_or_default();
            return Err(TrackingError::Provider(format!("{status}: {detail}")));
        }

        Ok(response)
    }
}

/// Recupera la cuenta conectada, renovando el token si hace falta.
pub fn connected_viewer(
    database: &Database,
    oauth: Option<&MalOAuth>,
    client: &MalClient,
) -> Result<MalViewer, TrackingError> {
    let token = fresh_token(database, oauth)?;

    match client.viewer(&token.access_token) {
        Ok(viewer) => Ok(viewer),
        Err(TrackingError::Unauthorized) => {
            let renewed = renew_session(database, oauth, &token)?;
            client.viewer(&renewed.access_token)
        }
        Err(error) => Err(error),
    }
}

/// Devuelve un token utilizable, renovándolo si ha caducado.
pub fn fresh_token(
    database: &Database,
    oauth: Option<&MalOAuth>,
) -> Result<StoredToken, TrackingError> {
    let stored = stored_token(database, PROVIDER_MAL)?;

    if is_expired(&stored) {
        renew_session(database, oauth, &stored)
    } else {
        Ok(stored)
    }
}

/// Renueva la sesión actual y persiste el token nuevo.
pub fn renew_session(
    database: &Database,
    oauth: Option<&MalOAuth>,
    current: &StoredToken,
) -> Result<StoredToken, TrackingError> {
    let oauth = oauth.ok_or(TrackingError::SessionExpired)?;
    let refresh_token = current
        .refresh_token
        .as_deref()
        .ok_or(TrackingError::SessionExpired)?;

    match oauth.refresh(refresh_token) {
        Ok(tokens) => {
            let stored = tokens.to_stored(PROVIDER_MAL);
            database.save_token(&stored)?;
            Ok(stored)
        }
        Err(AuthError::Network(message)) => Err(TrackingError::Network(message)),
        Err(_) => Err(TrackingError::SessionExpired),
    }
}

#[derive(Debug, Deserialize)]
struct UserPayload {
    id: i64,
    name: String,
    #[serde(default)]
    picture: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ListPayload {
    #[serde(default)]
    data: Vec<ListItem>,
}

#[derive(Debug, Deserialize)]
struct ListItem {
    node: Node,
    #[serde(default)]
    list_status: Option<ListStatus>,
}

#[derive(Debug, Deserialize)]
struct Node {
    id: i64,
    #[serde(default)]
    title: String,
    #[serde(default, rename = "num_episodes")]
    num_episodes: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct ListStatus {
    #[serde(default)]
    status: String,
    #[serde(default)]
    score: i64,
    #[serde(default, rename = "num_episodes_watched")]
    num_episodes_watched: i64,
    #[serde(default, rename = "updated_at")]
    updated_at: Option<String>,
}
