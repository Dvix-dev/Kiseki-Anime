//! Cliente GraphQL de AniList y gestión de la sesión guardada.
//!
//! El cliente usa el token persistido, renueva la sesión cuando el token ha
//! caducado (o cuando AniList responde 401) y devuelve datos ya tipados. La
//! sincronización del progreso se construye sobre esta misma capa.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::auth::{AniListOAuth, AuthError, PROVIDER_ANILIST};
use crate::db::{Database, MediaStatus, StoredToken};

use super::{is_expired, stored_token};

pub use super::TrackingError;

/// Endpoint GraphQL oficial de AniList.
pub const ANILIST_GRAPHQL_URL: &str = "https://graphql.anilist.co";

const VIEWER_QUERY: &str = "query Viewer { Viewer { id name avatar { large } } }";

const LIBRARY_QUERY: &str = "query Library($userId: Int) { MediaListCollection(userId: $userId, type: ANIME) { lists { entries { mediaId progress status score updatedAt media { episodes title { userPreferred } } } } } }";

const SAVE_ENTRY_MUTATION: &str = "mutation SaveEntry($mediaId: Int, $progress: Int, $status: MediaListStatus) { SaveMediaListEntry(mediaId: $mediaId, progress: $progress, status: $status) { id } }";

const TRENDING_QUERY: &str = "query Trending { Page(page: 1, perPage: 20) { media(sort: TRENDING_DESC, type: ANIME, status: RELEASING) { id title { userPreferred } coverImage { large } episodes } } }";

const SEARCH_QUERY: &str = "query Search($search: String, $genre: String, $year: Int, $format: MediaFormat, $status: MediaStatus, $sort: [MediaSort]) { Page(page: 1, perPage: 30) { media(search: $search, type: ANIME, genre: $genre, seasonYear: $year, format: $format, status: $status, sort: $sort) { id title { userPreferred } coverImage { large } episodes format status seasonYear averageScore } } }";

const DETAIL_QUERY: &str = "query Detail($id: Int) { Media(id: $id, type: ANIME) { id idMal title { userPreferred } description(asHtml: false) coverImage { large } bannerImage episodes duration format status seasonYear averageScore genres } }";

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

/// Resumen de un anime del catálogo, sin datos de la lista del usuario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaSummary {
    /// ID del anime en AniList.
    pub id: i64,
    /// Título preferido por el usuario.
    pub title: String,
    /// Portada, si AniList la tiene.
    pub cover_url: Option<String>,
    /// Total de episodios, si se conoce.
    pub episodes: Option<i64>,
    /// Formato de emisión (`TV`, `MOVIE`, `OVA`…), si se conoce.
    #[serde(default)]
    pub format: Option<String>,
    /// Estado de emisión en AniList (`RELEASING`, `FINISHED`…).
    #[serde(default)]
    pub status: Option<String>,
    /// Año de la temporada de estreno, si se conoce.
    #[serde(default)]
    pub season_year: Option<i64>,
    /// Puntuación media de la comunidad (0-100).
    #[serde(default)]
    pub average_score: Option<i64>,
}

/// Ficha completa de un anime del catálogo público.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaDetail {
    /// ID del anime en AniList.
    pub id: i64,
    /// ID del anime en MyAnimeList, que usa AniSkip.
    #[serde(default)]
    pub id_mal: Option<i64>,
    /// Título preferido por el usuario.
    pub title: String,
    /// Sinopsis sin etiquetas HTML, si AniList la tiene.
    pub description: Option<String>,
    /// Portada vertical.
    pub cover_url: Option<String>,
    /// Imagen de cabecera, si existe.
    pub banner_url: Option<String>,
    /// Total de episodios, si se conoce.
    pub episodes: Option<i64>,
    /// Duración de cada episodio en minutos.
    pub duration: Option<i64>,
    /// Formato de emisión (`TV`, `MOVIE`…).
    pub format: Option<String>,
    /// Estado de emisión en AniList.
    pub status: Option<String>,
    /// Año de la temporada de estreno.
    pub season_year: Option<i64>,
    /// Puntuación media de la comunidad (0-100).
    pub average_score: Option<i64>,
    /// Géneros del título.
    #[serde(default)]
    pub genres: Vec<String>,
}

/// Filtros del buscador global; los campos vacíos no acotan la búsqueda.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchFilters {
    /// Texto libre; si está vacío se listan los títulos más populares.
    #[serde(default)]
    pub search: String,
    /// Género de AniList (`Action`, `Romance`…).
    #[serde(default)]
    pub genre: Option<String>,
    /// Año de la temporada de estreno.
    #[serde(default)]
    pub year: Option<i64>,
    /// Formato de emisión (`TV`, `MOVIE`, `OVA`…).
    #[serde(default)]
    pub format: Option<String>,
    /// Estado de emisión (`RELEASING`, `FINISHED`…).
    #[serde(default)]
    pub status: Option<String>,
}

impl SearchFilters {
    /// Variables GraphQL con los filtros vacíos normalizados a `null`.
    ///
    /// Sin texto de búsqueda se ordena por popularidad, porque `SEARCH_MATCH`
    /// solo tiene sentido cuando hay una consulta.
    pub fn variables(&self) -> serde_json::Value {
        let search = (!self.search.trim().is_empty()).then(|| self.search.trim());

        serde_json::json!({
            "search": search,
            "genre": self.genre.as_deref().filter(|value| !value.is_empty()),
            "year": self.year,
            "format": self.format.as_deref().filter(|value| !value.is_empty()),
            "status": self.status.as_deref().filter(|value| !value.is_empty()),
            "sort": if search.is_some() {
                vec!["SEARCH_MATCH"]
            } else {
                vec!["POPULARITY_DESC"]
            },
        })
    }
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

    /// Descarga el catálogo de anime en emisión, ordenado por popularidad.
    ///
    /// La consulta es pública: no requiere token ni cuenta conectada.
    pub fn trending(&self) -> Result<Vec<MediaSummary>, TrackingError> {
        let payload: PagePayload = self.query_public(TRENDING_QUERY)?;

        Ok(payload
            .page
            .map(|page| page.media)
            .unwrap_or_default()
            .into_iter()
            .map(MediaSummaryNode::into_summary)
            .collect())
    }

    /// Busca anime en el catálogo público de AniList con filtros opcionales.
    ///
    /// La consulta no requiere cuenta: el buscador funciona sin conectar el
    /// tracking.
    pub fn search(&self, filters: &SearchFilters) -> Result<Vec<MediaSummary>, TrackingError> {
        let payload: PagePayload = self.send(SEARCH_QUERY, filters.variables(), None)?;

        Ok(payload
            .page
            .map(|page| page.media)
            .unwrap_or_default()
            .into_iter()
            .map(MediaSummaryNode::into_summary)
            .collect())
    }

    /// Recupera la ficha de un anime concreto del catálogo público.
    pub fn detail(&self, media_id: i64) -> Result<MediaDetail, TrackingError> {
        let payload: DetailPayload =
            self.send(DETAIL_QUERY, serde_json::json!({ "id": media_id }), None)?;

        payload
            .media
            .map(MediaDetailNode::into_detail)
            .ok_or_else(|| TrackingError::InvalidResponse("falta el campo Media".to_string()))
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
        self.send(query, variables, Some(access_token))
    }

    fn query_public<T: for<'de> Deserialize<'de>>(&self, query: &str) -> Result<T, TrackingError> {
        self.send(query, serde_json::json!({}), None)
    }

    fn send<T: for<'de> Deserialize<'de>>(
        &self,
        query: &str,
        variables: serde_json::Value,
        access_token: Option<&str>,
    ) -> Result<T, TrackingError> {
        let body = serde_json::json!({ "query": query, "variables": variables });

        let mut request = self.http.post(&self.endpoint).json(&body);

        if let Some(token) = access_token {
            request = request.header("Authorization", format!("Bearer {token}"));
        }

        let response = request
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
    let stored = stored_token(database, PROVIDER_ANILIST)?;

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
struct DetailPayload {
    #[serde(rename = "Media")]
    media: Option<MediaDetailNode>,
}

#[derive(Debug, Deserialize)]
struct PagePayload {
    #[serde(rename = "Page")]
    page: Option<Page>,
}

#[derive(Debug, Deserialize)]
struct Page {
    #[serde(default)]
    media: Vec<MediaSummaryNode>,
}

#[derive(Debug, Deserialize)]
struct MediaSummaryNode {
    id: i64,
    #[serde(default)]
    title: Option<MediaTitle>,
    #[serde(default, rename = "coverImage")]
    cover_image: Option<CoverImage>,
    #[serde(default)]
    episodes: Option<i64>,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default, rename = "seasonYear")]
    season_year: Option<i64>,
    #[serde(default, rename = "averageScore")]
    average_score: Option<i64>,
}

/// Sustituye los saltos de línea HTML de la sinopsis por saltos reales.
fn clean_description(value: Option<String>) -> Option<String> {
    let text = value?;
    let text = text
        .replace("<br>", "\n")
        .replace("<br />", "\n")
        .replace("<br/>", "\n")
        .replace("<i>", "")
        .replace("</i>", "")
        .replace("<b>", "")
        .replace("</b>", "");
    let text = text.trim().to_string();

    (!text.is_empty()).then_some(text)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct MediaDetailNode {
    id: i64,
    #[serde(default, rename = "idMal")]
    id_mal: Option<i64>,
    #[serde(default)]
    title: Option<MediaTitle>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    cover_image: Option<CoverImage>,
    #[serde(default)]
    banner_image: Option<String>,
    #[serde(default)]
    episodes: Option<i64>,
    #[serde(default)]
    duration: Option<i64>,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    season_year: Option<i64>,
    #[serde(default)]
    average_score: Option<i64>,
    #[serde(default)]
    genres: Vec<String>,
}

impl MediaDetailNode {
    fn into_detail(self) -> MediaDetail {
        let title = self
            .title
            .and_then(|title| title.user_preferred)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| format!("Anime {}", self.id));

        MediaDetail {
            id: self.id,
            id_mal: self.id_mal,
            title,
            description: clean_description(self.description),
            cover_url: self.cover_image.and_then(|cover| cover.large),
            banner_url: self.banner_image,
            episodes: self.episodes,
            duration: self.duration,
            format: self.format,
            status: self.status,
            season_year: self.season_year,
            average_score: self.average_score,
            genres: self.genres,
        }
    }
}

impl MediaSummaryNode {
    fn into_summary(self) -> MediaSummary {
        let title = self
            .title
            .and_then(|title| title.user_preferred)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| format!("Anime {}", self.id));

        MediaSummary {
            id: self.id,
            title,
            cover_url: self.cover_image.and_then(|cover| cover.large),
            episodes: self.episodes,
            format: self.format,
            status: self.status,
            season_year: self.season_year,
            average_score: self.average_score,
        }
    }
}

#[derive(Debug, Deserialize)]
struct CoverImage {
    #[serde(default)]
    large: Option<String>,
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
