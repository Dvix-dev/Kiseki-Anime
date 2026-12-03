//! Capa de persistencia local sobre SQLite.
//!
//! La base de datos guarda tres cosas: los ajustes de usuario, el progreso de
//! visionado (para sincronizar con AniList/MAL cuando haya conexión) y el
//! registro de extensiones instaladas. Las migraciones son idempotentes y se
//! controlan con `PRAGMA user_version`, por lo que abrir una base ya migrada no
//! vuelve a aplicar cambios.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub mod backup;
mod sync_queue;
mod tokens;

pub use sync_queue::PendingSync;
pub use tokens::StoredToken;

/// Versión de esquema que la aplicación espera tras aplicar las migraciones.
pub const SCHEMA_VERSION: i64 = 5;

/// Errores de la capa de persistencia.
#[derive(Debug, Error)]
pub enum DbError {
    /// Error devuelto por SQLite.
    #[error("error de SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Error al preparar el sistema de archivos de la base de datos.
    #[error("error de E/S al preparar la base de datos: {0}")]
    Io(#[from] std::io::Error),
    /// La lista de migraciones no es consecutiva.
    #[error("la migración {0} está fuera de orden o no es consecutiva")]
    InvalidMigration(i64),
    /// Un valor de entrada no es válido.
    #[error("valor no válido: {0}")]
    InvalidInput(String),
}

/// Resultado de las operaciones de persistencia.
pub type DbResult<T> = Result<T, DbError>;

/// Estado de visionado, alineado con AniList y MyAnimeList.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaStatus {
    /// En curso.
    Watching,
    /// Terminado.
    Completed,
    /// En pausa.
    Paused,
    /// Abandonado.
    Dropped,
    /// Pendiente de ver.
    Planning,
}

impl MediaStatus {
    /// Representación persistida en SQLite.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Watching => "watching",
            Self::Completed => "completed",
            Self::Paused => "paused",
            Self::Dropped => "dropped",
            Self::Planning => "planning",
        }
    }

    /// Convierte el valor almacenado en el enum correspondiente.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "watching" => Some(Self::Watching),
            "completed" => Some(Self::Completed),
            "paused" => Some(Self::Paused),
            "dropped" => Some(Self::Dropped),
            "planning" => Some(Self::Planning),
            _ => None,
        }
    }
}

/// Progreso local de un anime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimeProgress {
    /// ID del anime en el proveedor de tracking.
    pub anime_id: i64,
    /// Título mostrado en la biblioteca.
    pub title: String,
    /// Último episodio visto.
    pub episode: i64,
    /// Segundo exacto dentro del episodio.
    pub position_seconds: i64,
    /// Total de episodios, si se conoce.
    pub total_episodes: Option<i64>,
    /// Estado de visionado.
    pub status: MediaStatus,
    /// Puntuación asignada por el usuario (0-100), si la hay.
    #[serde(default)]
    pub score: Option<i64>,
    /// Última actualización local (ISO-8601, la fija SQLite).
    #[serde(default)]
    pub updated_at: String,
}

impl AnimeProgress {
    /// Crea un progreso nuevo en el episodio 0.
    pub fn new(anime_id: i64, title: impl Into<String>) -> Self {
        Self {
            anime_id,
            title: title.into(),
            episode: 0,
            position_seconds: 0,
            total_episodes: None,
            status: MediaStatus::Watching,
            score: None,
            updated_at: String::new(),
        }
    }
}

/// Extensión externa registrada en la aplicación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledExtension {
    /// Slug único de la extensión.
    pub id: String,
    /// Nombre legible.
    pub name: String,
    /// Versión semántica declarada.
    pub version: String,
    /// URL del manifiesto, si se instaló desde remoto.
    pub manifest_url: Option<String>,
    /// Manifiesto completo serializado, para reconstruir la extensión.
    #[serde(skip_serializing, default)]
    pub manifest_json: Option<String>,
    /// Indica si está activa.
    pub enabled: bool,
    /// Fecha de instalación (ISO-8601).
    #[serde(default)]
    pub installed_at: String,
}

struct Migration {
    version: i64,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        sql: include_str!("migrations/001_initial_schema.sql"),
    },
    Migration {
        version: 2,
        sql: include_str!("migrations/002_auth_tokens.sql"),
    },
    Migration {
        version: 3,
        sql: include_str!("migrations/003_sync_queue.sql"),
    },
    Migration {
        version: 4,
        sql: include_str!("migrations/004_progress_score.sql"),
    },
    Migration {
        version: 5,
        sql: include_str!("migrations/005_extension_manifest.sql"),
    },
];

/// Conexión a la base de datos local de Kiseki Anime.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Abre (o crea) la base de datos en la ruta indicada y aplica migraciones.
    pub fn open(path: impl AsRef<Path>) -> DbResult<Self> {
        let path = path.as_ref();

        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        let conn = Connection::open(path)?;
        Self::initialize(conn)
    }

    /// Abre una base de datos en memoria (tests y previsualizaciones).
    pub fn open_in_memory() -> DbResult<Self> {
        Self::initialize(Connection::open_in_memory()?)
    }

    fn initialize(conn: Connection) -> DbResult<Self> {
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.pragma_update(None, "foreign_keys", "ON")?;

        let mut database = Self { conn };
        database.run_migrations()?;

        Ok(database)
    }

    /// Versión de esquema almacenada en la base de datos.
    pub fn schema_version(&self) -> DbResult<i64> {
        let version = self
            .conn
            .pragma_query_value(None, "user_version", |row| row.get(0))?;

        Ok(version)
    }

    /// Aplica las migraciones pendientes en orden, cada una en su transacción.
    pub fn run_migrations(&mut self) -> DbResult<()> {
        let mut current = self.schema_version()?;

        for migration in MIGRATIONS {
            if migration.version <= current {
                continue;
            }

            if migration.version != current + 1 {
                return Err(DbError::InvalidMigration(migration.version));
            }

            let transaction = self.conn.transaction()?;
            transaction.execute_batch(migration.sql)?;
            transaction.pragma_update(None, "user_version", migration.version)?;
            transaction.commit()?;

            current = migration.version;
        }

        Ok(())
    }

    /// Nombres de las tablas de usuario presentes en la base de datos.
    pub fn table_names(&self) -> DbResult<Vec<String>> {
        let mut statement = self.conn.prepare(
            "SELECT name FROM sqlite_master \
             WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )?;

        let names = statement
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(names)
    }

    /// Comprueba si una tabla existe.
    pub fn table_exists(&self, name: &str) -> DbResult<bool> {
        let found: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [name],
                |row| row.get(0),
            )
            .optional()?;

        Ok(found.is_some())
    }

    // ----------------------------- Ajustes ---------------------------------

    /// Guarda o actualiza un ajuste de usuario.
    pub fn set_setting(&self, key: &str, value: &str) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO user_settings (key, value, updated_at) VALUES (?1, ?2, datetime('now')) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value],
        )?;

        Ok(())
    }

    /// Recupera un ajuste concreto.
    pub fn get_setting(&self, key: &str) -> DbResult<Option<String>> {
        let value = self
            .conn
            .query_row(
                "SELECT value FROM user_settings WHERE key = ?1",
                [key],
                |row| row.get(0),
            )
            .optional()?;

        Ok(value)
    }

    /// Devuelve todos los ajustes de usuario ordenados por clave.
    pub fn list_settings(&self) -> DbResult<BTreeMap<String, String>> {
        let mut statement = self
            .conn
            .prepare("SELECT key, value FROM user_settings ORDER BY key")?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut settings = BTreeMap::new();

        for row in rows {
            let (key, value) = row?;
            settings.insert(key, value);
        }

        Ok(settings)
    }

    /// Elimina un ajuste. Devuelve si existía.
    pub fn delete_setting(&self, key: &str) -> DbResult<bool> {
        let affected = self
            .conn
            .execute("DELETE FROM user_settings WHERE key = ?1", [key])?;

        Ok(affected > 0)
    }

    // ---------------------------- Progreso ---------------------------------

    /// Inserta o actualiza el progreso de un anime con la hora actual.
    pub fn upsert_progress(&self, progress: &AnimeProgress) -> DbResult<()> {
        self.upsert_progress_at(progress, None)
    }

    /// Inserta o actualiza el progreso fijando la marca temporal.
    ///
    /// `updated_at` son segundos UNIX y permite reflejar el instante en que el
    /// proveedor modificó la entrada; así una importación no se confunde con un
    /// cambio local y la conciliación posterior sigue siendo correcta.
    pub fn upsert_progress_at(
        &self,
        progress: &AnimeProgress,
        updated_at: Option<i64>,
    ) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO anime_progress \
                (anime_id, title, episode, position_seconds, total_episodes, status, score, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, COALESCE(datetime(?8, 'unixepoch'), datetime('now'))) \
             ON CONFLICT(anime_id) DO UPDATE SET \
                title = excluded.title, \
                episode = excluded.episode, \
                position_seconds = excluded.position_seconds, \
                total_episodes = excluded.total_episodes, \
                status = excluded.status, \
                score = excluded.score, \
                updated_at = excluded.updated_at",
            params![
                progress.anime_id,
                progress.title,
                progress.episode,
                progress.position_seconds,
                progress.total_episodes,
                progress.status.as_str(),
                progress.score,
                updated_at,
            ],
        )?;

        Ok(())
    }

    /// Guarda el segundo actual del episodio en curso.
    ///
    /// Solo actualiza la posición cuando el episodio coincide con el guardado:
    /// si el usuario va por delante del progreso, el episodio aún no se ha
    /// marcado como visto y no se adelanta la biblioteca. No toca la marca de
    /// actualización para no alterar la conciliación con los proveedores.
    pub fn save_playback_position(
        &self,
        anime_id: i64,
        episode: i64,
        seconds: i64,
    ) -> DbResult<bool> {
        if seconds < 0 {
            return Err(DbError::InvalidInput(
                "el segundo reproducido no puede ser negativo".to_string(),
            ));
        }

        let affected = self.conn.execute(
            "UPDATE anime_progress SET position_seconds = ?1 \
             WHERE anime_id = ?2 AND episode = ?3",
            params![seconds, anime_id, episode],
        )?;

        Ok(affected > 0)
    }

    /// Instante (segundos UNIX) de la última actualización de un anime.
    pub fn progress_updated_at(&self, anime_id: i64) -> DbResult<Option<i64>> {
        let seconds = self
            .conn
            .query_row(
                "SELECT CAST(strftime('%s', updated_at) AS INTEGER) \
                 FROM anime_progress WHERE anime_id = ?1",
                [anime_id],
                |row| row.get(0),
            )
            .optional()?;

        Ok(seconds)
    }

    /// Recupera el progreso de un anime.
    pub fn get_progress(&self, anime_id: i64) -> DbResult<Option<AnimeProgress>> {
        let progress = self
            .conn
            .query_row(
                "SELECT anime_id, title, episode, position_seconds, total_episodes, status, score, updated_at \
                 FROM anime_progress WHERE anime_id = ?1",
                [anime_id],
                progress_from_row,
            )
            .optional()?;

        Ok(progress)
    }

    /// Marca como visto hasta `episode`, conservando nota y total.
    ///
    /// El episodio se limita al total conocido y el estado pasa a `Completed`
    /// al alcanzarlo. El segundo dentro del episodio vuelve a cero.
    pub fn record_watched_episode(
        &self,
        anime_id: i64,
        title: &str,
        episode: i64,
        total_episodes: Option<i64>,
    ) -> DbResult<AnimeProgress> {
        let title = title.trim();

        if title.is_empty() {
            return Err(DbError::InvalidInput(
                "el título no puede estar vacío".to_string(),
            ));
        }

        if episode < 0 {
            return Err(DbError::InvalidInput(
                "el episodio no puede ser negativo".to_string(),
            ));
        }

        if total_episodes.is_some_and(|total| total < 0) {
            return Err(DbError::InvalidInput(
                "el total de episodios no puede ser negativo".to_string(),
            ));
        }

        let existing = self.get_progress(anime_id)?;
        let total_episodes =
            total_episodes.or_else(|| existing.as_ref().and_then(|item| item.total_episodes));
        let episode = match total_episodes {
            Some(total) if total > 0 => episode.min(total),
            _ => episode,
        };
        let status = match total_episodes {
            Some(total) if total > 0 && episode >= total => MediaStatus::Completed,
            _ => MediaStatus::Watching,
        };

        let progress = AnimeProgress {
            anime_id,
            title: title.to_string(),
            episode,
            position_seconds: 0,
            total_episodes,
            status,
            score: existing.and_then(|item| item.score),
            updated_at: String::new(),
        };

        self.upsert_progress(&progress)?;

        Ok(self.get_progress(anime_id)?.unwrap_or(progress))
    }

    /// Lista el progreso ordenado por la actualización más reciente.
    pub fn list_progress(&self) -> DbResult<Vec<AnimeProgress>> {
        let mut statement = self.conn.prepare(
            "SELECT anime_id, title, episode, position_seconds, total_episodes, status, score, updated_at \
             FROM anime_progress ORDER BY updated_at DESC, anime_id ASC",
        )?;

        let rows = statement
            .query_map([], progress_from_row)?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    /// Elimina el progreso de un anime. Devuelve si existía.
    pub fn delete_progress(&self, anime_id: i64) -> DbResult<bool> {
        let affected = self
            .conn
            .execute("DELETE FROM anime_progress WHERE anime_id = ?1", [anime_id])?;

        Ok(affected > 0)
    }

    // --------------------------- Extensiones -------------------------------

    /// Registra o actualiza una extensión instalada.
    pub fn install_extension(&self, extension: &InstalledExtension) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO installed_extensions \
                (id, name, version, manifest_url, manifest_json, enabled, installed_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, datetime('now'), datetime('now')) \
             ON CONFLICT(id) DO UPDATE SET \
                name = excluded.name, \
                version = excluded.version, \
                manifest_url = excluded.manifest_url, \
                manifest_json = excluded.manifest_json, \
                enabled = excluded.enabled, \
                updated_at = excluded.updated_at",
            params![
                extension.id,
                extension.name,
                extension.version,
                extension.manifest_url,
                extension.manifest_json,
                extension.enabled,
            ],
        )?;

        Ok(())
    }

    /// Lista las extensiones instaladas.
    pub fn list_extensions(&self) -> DbResult<Vec<InstalledExtension>> {
        let mut statement = self.conn.prepare(
            "SELECT id, name, version, manifest_url, manifest_json, enabled, installed_at \
             FROM installed_extensions ORDER BY name ASC",
        )?;

        let rows = statement
            .query_map([], |row| {
                Ok(InstalledExtension {
                    id: row.get("id")?,
                    name: row.get("name")?,
                    version: row.get("version")?,
                    manifest_url: row.get("manifest_url")?,
                    manifest_json: row.get("manifest_json")?,
                    enabled: row.get::<_, i64>("enabled")? != 0,
                    installed_at: row.get("installed_at")?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(rows)
    }

    /// Activa o desactiva una extensión. Devuelve si existía.
    pub fn set_extension_enabled(&self, id: &str, enabled: bool) -> DbResult<bool> {
        let affected = self.conn.execute(
            "UPDATE installed_extensions SET enabled = ?2, updated_at = datetime('now') WHERE id = ?1",
            params![id, enabled],
        )?;

        Ok(affected > 0)
    }

    /// Elimina una extensión instalada. Devuelve si existía.
    pub fn remove_extension(&self, id: &str) -> DbResult<bool> {
        let affected = self
            .conn
            .execute("DELETE FROM installed_extensions WHERE id = ?1", [id])?;

        Ok(affected > 0)
    }
}

fn progress_from_row(row: &Row<'_>) -> rusqlite::Result<AnimeProgress> {
    let status: String = row.get("status")?;

    Ok(AnimeProgress {
        anime_id: row.get("anime_id")?,
        title: row.get("title")?,
        episode: row.get("episode")?,
        position_seconds: row.get("position_seconds")?,
        total_episodes: row.get("total_episodes")?,
        status: MediaStatus::parse(&status).unwrap_or(MediaStatus::Watching),
        score: row.get("score")?,
        updated_at: row.get("updated_at")?,
    })
}
