//! Persistencia de los tokens OAuth2 obtenidos por la capa de autenticación.

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

use super::{Database, DbResult};

/// Token OAuth2 almacenado para un proveedor de tracking concreto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoredToken {
    /// Proveedor (`anilist`, `mal`).
    pub provider: String,
    /// Token de acceso.
    pub access_token: String,
    /// Token de refresco, si el proveedor lo concede.
    pub refresh_token: Option<String>,
    /// Tipo de token (`Bearer`).
    pub token_type: String,
    /// Instante de expiración en segundos UNIX.
    pub expires_at: i64,
}

impl Database {
    /// Guarda o reemplaza el token de un proveedor.
    pub fn save_token(&self, token: &StoredToken) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO auth_tokens (provider, access_token, refresh_token, token_type, expires_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, datetime('now')) \
             ON CONFLICT(provider) DO UPDATE SET \
                access_token = excluded.access_token, \
                refresh_token = excluded.refresh_token, \
                token_type = excluded.token_type, \
                expires_at = excluded.expires_at, \
                updated_at = excluded.updated_at",
            params![
                token.provider,
                token.access_token,
                token.refresh_token,
                token.token_type,
                token.expires_at,
            ],
        )?;

        Ok(())
    }

    /// Recupera el token de un proveedor.
    pub fn get_token(&self, provider: &str) -> DbResult<Option<StoredToken>> {
        let token = self
            .conn
            .query_row(
                "SELECT provider, access_token, refresh_token, token_type, expires_at \
                 FROM auth_tokens WHERE provider = ?1",
                [provider],
                |row| {
                    Ok(StoredToken {
                        provider: row.get("provider")?,
                        access_token: row.get("access_token")?,
                        refresh_token: row.get("refresh_token")?,
                        token_type: row.get("token_type")?,
                        expires_at: row.get("expires_at")?,
                    })
                },
            )
            .optional()?;

        Ok(token)
    }

    /// Elimina el token de un proveedor. Devuelve si existía.
    pub fn delete_token(&self, provider: &str) -> DbResult<bool> {
        let affected = self
            .conn
            .execute("DELETE FROM auth_tokens WHERE provider = ?1", [provider])?;

        Ok(affected > 0)
    }
}
