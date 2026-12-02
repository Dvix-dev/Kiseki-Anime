//! Motor agnóstico de extensiones externas.
//!
//! El núcleo de Kiseki no aloja ni incluye contenido: solo conoce manifiestos y
//! delega la resolución de fuentes en plugins que el usuario gestiona por su
//! cuenta. Este módulo define el contrato que debe cumplir toda extensión; el
//! cargador dinámico y el gestor de la UI llegan en la Fase 2 del roadmap.

use serde::{Deserialize, Serialize};
use thiserror::Error;

mod client;
mod loader;
mod mock;

pub use client::{installed_extension, HttpExtension};
pub use loader::{ManifestLoader, MAX_MANIFEST_BYTES};
pub use mock::{MockProvider, BIG_BUCK_BUNNY_URL, MOCK_PROVIDER_ID};

/// Errores de validación de manifiestos de extensión.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ExtensionError {
    /// El identificador no cumple el formato de slug.
    #[error("el identificador de la extensión no es un slug válido: {0}")]
    InvalidId(String),
    /// La extensión no declara ninguna capacidad.
    #[error("la extensión no declara ninguna capacidad")]
    NoCapabilities,
    /// La URL base no usa http(s).
    #[error("la URL base de la extensión no es http(s): {0}")]
    InvalidBaseUrl(String),
    /// El nombre está vacío.
    #[error("la extensión no tiene nombre")]
    MissingName,
    /// La extensión no pudo completar la operación solicitada.
    #[error("la extensión falló: {0}")]
    Failed(String),
}

/// Capacidades que una extensión puede declarar en su manifiesto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExtensionCapability {
    /// Búsqueda de títulos.
    Search,
    /// Ficha de detalle de un anime.
    AnimeInfo,
    /// Listado de episodios.
    Episodes,
    /// Resolución de fuentes de reproducción.
    StreamSources,
}

/// Manifiesto que debe exponer toda extensión externa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionManifest {
    /// Slug único (`mi-extension`).
    pub id: String,
    /// Nombre legible.
    pub name: String,
    /// Versión semántica.
    pub version: String,
    /// Descripción opcional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Origen declarado por la extensión.
    pub base_url: String,
    /// Idiomas soportados (ISO 639-1).
    #[serde(default)]
    pub languages: Vec<String>,
    /// Capacidades declaradas.
    pub capabilities: Vec<ExtensionCapability>,
}

/// Métodos que toda extensión debe implementar para ser compatible.
pub const REQUIRED_CONTRACT_METHODS: [&str; 4] =
    ["search", "getAnimeInfo", "getEpisodes", "getStreamSources"];

/// Consulta de búsqueda enviada a una extensión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    /// Texto libre introducido por el usuario.
    pub query: String,
    /// Idioma preferido (ISO 639-1).
    pub language: String,
}

/// Referencia a un título dentro de una extensión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimeRequest {
    /// ID del título tal y como lo usa la extensión.
    pub anime_id: String,
    /// Idioma preferido (ISO 639-1).
    pub language: String,
}

/// Petición de fuentes de reproducción de un episodio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamRequest {
    /// ID del título tal y como lo usa la extensión.
    pub anime_id: String,
    /// Número de episodio (1 = primero).
    pub episode: u32,
    /// Idioma del audio solicitado (doblaje o VO).
    pub audio_language: String,
    /// Idiomas de subtítulos aceptados; vacío significa cualquiera.
    #[serde(default)]
    pub subtitle_languages: Vec<String>,
}

/// Resultado de búsqueda normalizado por el contrato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResultItem {
    /// ID interno de la extensión.
    pub id: String,
    /// Título mostrado al usuario.
    pub title: String,
    /// Año de estreno, si se conoce.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<u32>,
    /// Portada, si la extensión la proporciona.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_url: Option<String>,
}

/// Ficha de un título resuelta por una extensión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimeInfo {
    /// ID interno de la extensión.
    pub id: String,
    /// Título mostrado al usuario.
    pub title: String,
    /// Sinopsis en texto plano, si existe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synopsis: Option<String>,
    /// Total de episodios, si se conoce.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_count: Option<u32>,
    /// Idiomas disponibles para el título.
    #[serde(default)]
    pub languages: Vec<String>,
}

/// Formato de un archivo de subtítulos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubtitleFormat {
    /// Advanced SubStation Alpha.
    Ass,
    /// SubRip.
    Srt,
}

/// Pista de subtítulos asociada a una fuente de vídeo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleTrack {
    /// URL del archivo de subtítulos (responsabilidad de la extensión).
    pub url: String,
    /// Idioma de la pista (ISO 639-1).
    pub language: String,
    /// Formato del archivo.
    pub format: SubtitleFormat,
}

/// Episodio listado por una extensión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EpisodeSummary {
    /// ID interno del episodio.
    pub id: String,
    /// Número de episodio (1 = primero).
    pub number: u32,
    /// Título del episodio, si se conoce.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Idiomas de audio disponibles.
    #[serde(default)]
    pub audio_languages: Vec<String>,
    /// Subtítulos disponibles para el episodio.
    #[serde(default)]
    pub subtitles: Vec<SubtitleTrack>,
}

/// Fuente de reproducción resuelta por una extensión.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamSource {
    /// URL del stream; la extensión es responsable de su origen.
    pub url: String,
    /// Calidad declarada (`1080p`, `4K`…).
    pub quality: String,
    /// Idioma del audio.
    pub language: String,
    /// Subtítulos asociados a esta fuente.
    #[serde(default)]
    pub subtitles: Vec<SubtitleTrack>,
}

/// Contrato que debe implementar toda extensión de fuentes.
///
/// El núcleo solo consume estas operaciones: no conoce el origen del contenido
/// ni los detalles de cada proveedor. Las implementaciones deben ser seguras
/// para usarse desde varios hilos.
pub trait SourceExtension: Send + Sync {
    /// Manifiesto declarado por la extensión.
    fn manifest(&self) -> &ExtensionManifest;

    /// Busca títulos por texto libre.
    fn search(&self, query: &SearchQuery) -> Result<Vec<SearchResultItem>, ExtensionError>;

    /// Devuelve la ficha de un título.
    fn anime_info(&self, request: &AnimeRequest) -> Result<AnimeInfo, ExtensionError>;

    /// Lista los episodios disponibles de un título.
    fn episodes(&self, request: &AnimeRequest) -> Result<Vec<EpisodeSummary>, ExtensionError>;

    /// Resuelve las fuentes de reproducción de un episodio.
    fn stream_sources(&self, request: &StreamRequest) -> Result<Vec<StreamSource>, ExtensionError>;
}

/// Comprueba que un identificador es un slug en minúsculas separado por guiones.
pub fn is_valid_slug(id: &str) -> bool {
    !id.is_empty()
        && id.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
        && !id.starts_with('-')
        && !id.ends_with('-')
        && !id.contains("--")
}

/// Valida un manifiesto antes de registrarlo en el motor de extensiones.
pub fn validate_manifest(manifest: &ExtensionManifest) -> Result<(), ExtensionError> {
    if !is_valid_slug(&manifest.id) {
        return Err(ExtensionError::InvalidId(manifest.id.clone()));
    }

    if manifest.name.trim().is_empty() {
        return Err(ExtensionError::MissingName);
    }

    if !(manifest.base_url.starts_with("https://") || manifest.base_url.starts_with("http://")) {
        return Err(ExtensionError::InvalidBaseUrl(manifest.base_url.clone()));
    }

    if manifest.capabilities.is_empty() {
        return Err(ExtensionError::NoCapabilities);
    }

    Ok(())
}
