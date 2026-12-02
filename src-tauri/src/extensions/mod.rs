//! Motor agnóstico de extensiones externas.
//!
//! El núcleo de Kiseki no aloja ni incluye contenido: solo conoce manifiestos y
//! delega la resolución de fuentes en plugins que el usuario gestiona por su
//! cuenta. El cargador dinámico se implementa en la Fase 2 del roadmap.

use serde::{Deserialize, Serialize};
use thiserror::Error;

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
pub const REQUIRED_CONTRACT_METHODS: [&str; 4] = [
    "search",
    "get_anime_info",
    "get_episodes",
    "get_stream_sources",
];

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
