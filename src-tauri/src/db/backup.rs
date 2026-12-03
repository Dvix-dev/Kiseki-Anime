//! Copias de seguridad en JSON de los datos locales.
//!
//! La copia incluye ajustes, progreso e extensiones instaladas (con su
//! manifiesto) para poder restaurarla en otro equipo. No contiene tokens de
//! AniList ni de MyAnimeList: esos viven en otra tabla y nunca se exportan.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{AnimeProgress, Database, DbError, InstalledExtension};

/// Versión del formato de copia que entiende esta aplicación.
pub const BACKUP_VERSION: u32 = 1;

/// Clave de SQLite que activa o desactiva las copias automáticas.
pub const AUTOMATIC_BACKUP_SETTING: &str = "automatic_backup";

/// Clave de SQLite con el instante de la última copia automática.
pub const LAST_AUTOMATIC_BACKUP_SETTING: &str = "last_automatic_backup";

/// Prefijo de los archivos de copia automática.
pub const AUTOMATIC_BACKUP_PREFIX: &str = "kiseki-auto-";

/// Intervalo entre copias automáticas (24 horas).
pub const AUTOMATIC_BACKUP_INTERVAL_SECS: u64 = 24 * 60 * 60;

/// Número de copias automáticas que se conservan.
pub const AUTOMATIC_BACKUP_RETENTION: usize = 7;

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
        settings: database
            .list_settings()?
            .into_iter()
            .filter(|(key, _)| !crate::credentials::is_secret_setting(key))
            .collect(),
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

    let mut imported_settings = 0;

    for (key, value) in &backup.settings {
        if crate::credentials::is_secret_setting(key) {
            continue;
        }

        database.set_setting(key, value)?;
        imported_settings += 1;
    }

    for progress in &backup.progress {
        database.upsert_progress(progress)?;
    }

    for extension in &backup.extensions {
        database.install_extension(&extension.clone().into_installed())?;
    }

    Ok(BackupSummary {
        settings: imported_settings,
        progress: backup.progress.len(),
        extensions: backup.extensions.len(),
    })
}

/// Indica si las copias automáticas están activas (lo están por defecto).
pub fn automatic_backups_enabled(database: &Database) -> Result<bool, BackupError> {
    Ok(database.get_setting(AUTOMATIC_BACKUP_SETTING)?.as_deref() != Some("false"))
}

/// Escribe una copia automática si ha pasado el intervalo desde la última.
pub fn automatic_backup(
    database: &Database,
    directory: impl AsRef<Path>,
) -> Result<Option<BackupSummary>, BackupError> {
    automatic_backup_at(database, directory, unix_now())
}

/// Variante de [`automatic_backup`] con el instante inyectable para tests.
pub fn automatic_backup_at(
    database: &Database,
    directory: impl AsRef<Path>,
    now: u64,
) -> Result<Option<BackupSummary>, BackupError> {
    if !automatic_backups_enabled(database)? {
        return Ok(None);
    }

    let last = database
        .get_setting(LAST_AUTOMATIC_BACKUP_SETTING)?
        .and_then(|value| value.parse::<u64>().ok());

    if last.is_some_and(|last| now.saturating_sub(last) < AUTOMATIC_BACKUP_INTERVAL_SECS) {
        return Ok(None);
    }

    let directory = directory.as_ref();
    std::fs::create_dir_all(directory)?;

    let summary = export_backup(
        database,
        directory.join(format!("{AUTOMATIC_BACKUP_PREFIX}{now}.json")),
    )?;

    database.set_setting(LAST_AUTOMATIC_BACKUP_SETTING, &now.to_string())?;
    prune_automatic_backups(directory, AUTOMATIC_BACKUP_RETENTION)?;

    Ok(Some(summary))
}

/// Elimina las copias automáticas más antiguas conservando `retention`.
pub fn prune_automatic_backups(
    directory: impl AsRef<Path>,
    retention: usize,
) -> Result<usize, BackupError> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error.into()),
    };

    let mut backups: Vec<(u64, PathBuf)> = Vec::new();

    for entry in entries {
        let path = entry?.path();
        let name = path.file_name().and_then(|name| name.to_str());

        let Some(stamp) = name
            .and_then(|name| name.strip_prefix(AUTOMATIC_BACKUP_PREFIX))
            .and_then(|name| name.strip_suffix(".json"))
            .and_then(|stamp| stamp.parse::<u64>().ok())
        else {
            continue;
        };

        backups.push((stamp, path));
    }

    backups.sort_by_key(|(stamp, _)| *stamp);

    let mut removed = 0;
    let excess = backups.len().saturating_sub(retention);

    for (_, path) in backups.into_iter().take(excess) {
        if std::fs::remove_file(path).is_ok() {
            removed += 1;
        }
    }

    Ok(removed)
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default()
}
