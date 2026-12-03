//! Comprobación de actualizaciones contra las releases públicas de GitHub.
//!
//! Solo se consulta la API al arrancar (si el usuario lo permite) y nunca se
//! descarga ni ejecuta nada: el aviso muestra las notas de la versión y enlaza
//! a la release para que el usuario decida cuándo actualizar.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::db::{Database, DbResult};

/// Repositorio del proyecto del que se leen las releases.
pub const GITHUB_REPOSITORY: &str = "Dvix-dev/Kiseki-Anime";

/// URL pública de la última release.
pub const RELEASES_URL: &str = "https://github.com/Dvix-dev/Kiseki-Anime/releases/latest";

/// Clave de SQLite que activa la comprobación al arrancar.
pub const CHECK_UPDATES_SETTING: &str = "check_updates_enabled";

/// Clave de SQLite que activa el aviso con las novedades.
pub const RELEASE_NOTES_SETTING: &str = "release_notes_enabled";

/// Clave de SQLite con la última versión cuyas novedades ya se mostraron.
pub const SEEN_VERSION_SETTING: &str = "seen_release_version";

/// Máximo de caracteres de las notas que se envían al frontend.
const MAX_NOTES_CHARS: usize = 4_000;

/// Errores de la comprobación de actualizaciones.
#[derive(Debug, Error)]
pub enum UpdateError {
    /// No se pudo contactar con GitHub.
    #[error("no se pudo consultar GitHub: {0}")]
    Network(String),
    /// GitHub respondió con un estado de error.
    #[error("GitHub respondió con un error: {0}")]
    Http(String),
    /// La respuesta no tiene el formato esperado.
    #[error("respuesta inválida de GitHub: {0}")]
    InvalidResponse(String),
}

/// Preferencias de actualizaciones guardadas en SQLite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePreferences {
    /// Buscar actualizaciones al abrir la aplicación.
    pub check_updates: bool,
    /// Mostrar las novedades de cada versión nueva.
    pub show_release_notes: bool,
    /// Última versión cuyas novedades ya se mostraron.
    #[serde(default)]
    pub seen_version: Option<String>,
}

impl Default for UpdatePreferences {
    fn default() -> Self {
        Self {
            check_updates: true,
            show_release_notes: true,
            seen_version: None,
        }
    }
}

impl UpdatePreferences {
    /// Lee las preferencias guardadas, aplicando los valores por defecto.
    pub fn load(database: &Database) -> DbResult<Self> {
        Ok(Self {
            check_updates: enabled_setting(database, CHECK_UPDATES_SETTING)?.unwrap_or(true),
            show_release_notes: enabled_setting(database, RELEASE_NOTES_SETTING)?.unwrap_or(true),
            seen_version: database.get_setting(SEEN_VERSION_SETTING)?,
        })
    }

    /// Persiste las dos opciones y devuelve las preferencias normalizadas.
    ///
    /// La versión ya vista se conserva: solo la actualiza
    /// [`mark_release_seen`] cuando el aviso se muestra o se cierra.
    pub fn save(self, database: &Database) -> DbResult<Self> {
        database.set_setting(CHECK_UPDATES_SETTING, bool_value(self.check_updates))?;
        database.set_setting(RELEASE_NOTES_SETTING, bool_value(self.show_release_notes))?;

        Ok(Self {
            seen_version: database.get_setting(SEEN_VERSION_SETTING)?,
            ..self
        })
    }
}

/// Marca una versión como vista para no repetir sus novedades.
pub fn mark_release_seen(database: &Database, version: &str) -> DbResult<()> {
    let version = version.trim();

    if version.is_empty() {
        return Ok(());
    }

    database.set_setting(SEEN_VERSION_SETTING, version)
}

fn enabled_setting(database: &Database, key: &str) -> DbResult<Option<bool>> {
    Ok(database.get_setting(key)?.map(|value| {
        !matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "false" | "0" | "no"
        )
    }))
}

const fn bool_value(enabled: bool) -> &'static str {
    if enabled {
        "true"
    } else {
        "false"
    }
}

/// Resultado de la comprobación de la última release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    /// Versión instalada.
    pub current_version: String,
    /// Última versión publicada en GitHub.
    pub latest_version: String,
    /// Indica si la última versión es más reciente que la instalada.
    pub update_available: bool,
    /// Notas de la release, ya normalizadas.
    pub release_notes: String,
    /// Enlace a la release en GitHub.
    pub release_url: String,
    /// Fecha de publicación en ISO-8601, si GitHub la incluye.
    pub published_at: Option<String>,
}

/// Release tal y como la devuelve la API de GitHub.
#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    html_url: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
}

/// Cliente mínimo de la API de releases de GitHub.
#[derive(Debug, Clone)]
pub struct UpdateChecker {
    endpoint: String,
    http: reqwest::blocking::Client,
}

impl Default for UpdateChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl UpdateChecker {
    /// Cliente apuntando a la última release del repositorio oficial.
    pub fn new() -> Self {
        Self::with_endpoint(format!(
            "https://api.github.com/repos/{GITHUB_REPOSITORY}/releases/latest"
        ))
    }

    /// Cliente con un endpoint explícito (tests y proxies).
    pub fn with_endpoint(endpoint: impl Into<String>) -> Self {
        let http = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent(format!("Kiseki-Anime/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .unwrap_or_default();

        Self {
            endpoint: endpoint.into(),
            http,
        }
    }

    /// Consulta la última release; `None` si el repositorio aún no publicó ninguna.
    pub fn check(&self, current_version: &str) -> Result<Option<UpdateInfo>, UpdateError> {
        let response = self
            .http
            .get(&self.endpoint)
            .header("Accept", "application/vnd.github+json")
            .send()
            .map_err(|error| UpdateError::Network(error.to_string()))?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }

        if !response.status().is_success() {
            return Err(UpdateError::Http(response.status().as_u16().to_string()));
        }

        let release: GitHubRelease = response
            .json()
            .map_err(|error| UpdateError::InvalidResponse(error.to_string()))?;

        let latest_version = normalize_version(&release.tag_name);

        Ok(Some(UpdateInfo {
            current_version: normalize_version(current_version),
            update_available: is_newer_version(&latest_version, current_version),
            release_notes: release_notes(release.body.as_deref()),
            release_url: release.html_url.unwrap_or_else(|| RELEASES_URL.to_string()),
            published_at: release.published_at,
            latest_version,
        }))
    }
}

/// Quita el prefijo `v` de una etiqueta de versión.
pub fn normalize_version(version: &str) -> String {
    version.trim().trim_start_matches(['v', 'V']).to_string()
}

/// Indica si `latest` es una versión superior a `current`.
///
/// La comparación es numérica por segmentos (`0.10.0` es mayor que `0.9.0`) e
/// ignora los sufijos de pre-release. Una versión inválida nunca es más nueva.
pub fn is_newer_version(latest: &str, current: &str) -> bool {
    let (Some(latest_parts), Some(current_parts)) = (numeric_parts(latest), numeric_parts(current))
    else {
        return false;
    };

    let length = latest_parts.len().max(current_parts.len());

    for index in 0..length {
        let latest_part = latest_parts.get(index).copied().unwrap_or(0);
        let current_part = current_parts.get(index).copied().unwrap_or(0);

        if latest_part != current_part {
            return latest_part > current_part;
        }
    }

    false
}

fn numeric_parts(version: &str) -> Option<Vec<u64>> {
    let normalized = normalize_version(version);
    let core = normalized.split(['-', '+']).next()?;
    let mut parts = Vec::new();

    for part in core.split('.') {
        parts.push(part.parse::<u64>().ok()?);
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts)
    }
}

fn release_notes(body: Option<&str>) -> String {
    let body = body.unwrap_or("").trim();

    if body.is_empty() {
        return "Esta versión no incluye notas publicadas.".to_string();
    }

    let mut notes: String = body.chars().take(MAX_NOTES_CHARS).collect();

    if body.chars().count() > MAX_NOTES_CHARS {
        notes.push_str("\n\n…");
    }

    notes
}
