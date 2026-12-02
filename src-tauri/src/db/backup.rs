//! Copias de seguridad en JSON de los datos locales.
//!
//! La copia incluye ajustes, progreso e extensiones instaladas (con su
//! manifiesto) para poder restaurarla en otro equipo. No contiene tokens de
//! AniList ni de MyAnimeList: esos viven en otra tabla y nunca se exportan.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{AnimeProgress, Database, DbError, InstalledExtension};

/// Versión del formato de copia que entiende esta aplicación.
pub const BACKUP_VERSION: u32 = 1;

/// Errores al exportar o importar una copia de seguridad.
#[derive(Debug, Error)]
pub enum BackupError {
    /// No se pudo leer o escribir el archivo.
    #[error("error de E/S en la copia de seguridad: {0}")]
    Io(#[from] std::io::Error),
    /// El archivo no es un JSON válido o no tiene el formato esperado.
    #[error("la copia de seguridad no es válida: {0}")]
    Json(#[from] serde_json::Error),
    /// Fallo al aplicar los datos sobre SQLite.
    #[error("error de base de datos al aplicar la copia: {0}")]
    Database(#[from] DbError),
    /// La copia se creó con una versión más reciente de la aplicación.
    #[error("versión de copia no soportada: {0}")]
    UnsupportedVersion(u32),
}

/// Resumen de los datos exportados o importados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummary {
    /// Número de ajustes.
    pub settings: usize,
    /// Número de entradas de progreso.
    pub progress: usize,
    /// Número de extensiones.
    pub extensions: usize,
}

/// Extensión dentro de una copia de seguridad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupExtension {
    /// Slug único.
    pub id: String,
    /// Nombre visible.
    pub name: String,
    /// Versión declarada.
    pub version: String,
    /// URL del manifiesto, si se instaló desde remoto.
    #[serde(default)]
    pub manifest_url: Option<String>,
    /// Manifiesto serializado, necesario para reconstruir la extensión.
    #[serde(default)]
    pub manifest_json: Option<String>,
    /// Indica si estaba activa.
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_enabled() -> bool {
    true
}

impl From<InstalledExtension> for BackupExtension {
    fn from(extension: InstalledExtension) -> Self {
        Self {
            id: extension.id,
            name: extension.name,
            version: extension.version,
            manifest_url: extension.manifest_url,
            manifest_json: extension.manifest_json,
            enabled: extension.enabled,
        }
    }
}

impl BackupExtension {
    fn into_installed(self) -> InstalledExtension {
        InstalledExtension {
            id: self.id,
            name: self.name,
            version: self.version,
            manifest_url: self.manifest_url,
            manifest_json: self.manifest_json,
            enabled: self.enabled,
            installed_at: String::new(),
        }
    }
}

/// Contenido completo de una copia de seguridad.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    /// Versión del formato.
    pub version: u32,
    /// Instante de creación en segundos UNIX.
    pub exported_at: u64,
    /// Ajustes del usuario.
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
    /// Progreso local de cada anime.
    #[serde(default)]
    pub progress: Vec<AnimeProgress>,
    /// Extensiones instaladas.
    #[serde(default)]
    pub extensions: Vec<BackupExtension>,
}

/// Escribe una copia de seguridad en `path`, creando sus directorios.
pub fn export_backup(
    database: &Database,
    path: impl AsRef<Path>,
) -> Result<BackupSummary, BackupError> {
    let path = path.as_ref();

    if path.as_os_str().is_empty() {
        return Err(BackupError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "la ruta de la copia está vacía",
        )));
    }

    let backup = Backup {
        version: BACKUP_VERSION,
        exported_at: unix_now(),
        settings: database.list_settings()?,
        progress: database.list_progress()?,
        extensions: database
            .list_extensions()?
            .into_iter()
            .map(BackupExtension::from)
            .collect(),
    };

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    std::fs::write(path, serde_json::to_string_pretty(&backup)?)?;

    Ok(BackupSummary {
        settings: backup.settings.len(),
        progress: backup.progress.len(),
        extensions: backup.extensions.len(),
    })
}

/// Fusiona una copia de seguridad con los datos actuales.
///
/// Los ajustes y el progreso se sobrescriben por clave y las extensiones se
/// instalan o actualizan; nada que no esté en la copia se elimina.
pub fn import_backup(
    database: &Database,
    path: impl AsRef<Path>,
) -> Result<BackupSummary, BackupError> {
    let contents = std::fs::read_to_string(path)?;
    let backup: Backup = serde_json::from_str(&contents)?;

    if backup.version > BACKUP_VERSION {
        return Err(BackupError::UnsupportedVersion(backup.version));
    }

    for (key, value) in &backup.settings {
        database.set_setting(key, value)?;
    }

    for progress in &backup.progress {
        database.upsert_progress(progress)?;
    }

    for extension in &backup.extensions {
        database.install_extension(&extension.clone().into_installed())?;
    }

    Ok(BackupSummary {
        settings: backup.settings.len(),
        progress: backup.progress.len(),
        extensions: backup.extensions.len(),
    })
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}
