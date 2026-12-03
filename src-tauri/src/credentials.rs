//! Credenciales OAuth de los proveedores de tracking.
//!
//! Se guardan en SQLite para poder configurar AniList y MyAnimeList desde la
//! propia app, sin editar `.env`. Las variables de entorno siguen funcionando
//! como respaldo. Los secretos nunca se devuelven al frontend ni se incluyen en
//! las copias de seguridad.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use url::Url;

use crate::db::{Database, DbResult};

/// Claves de SQLite de AniList.
pub const ANILIST_CLIENT_ID_SETTING: &str = "anilist_client_id";
/// Secreto de AniList (nunca se exporta).
pub const ANILIST_CLIENT_SECRET_SETTING: &str = "anilist_client_secret";
/// Redirect URI registrada en AniList.
pub const ANILIST_REDIRECT_SETTING: &str = "anilist_redirect_uri";

/// Claves de SQLite de MyAnimeList.
pub const MAL_CLIENT_ID_SETTING: &str = "mal_client_id";
/// Secreto de MyAnimeList (nunca se exporta).
pub const MAL_CLIENT_SECRET_SETTING: &str = "mal_client_secret";
/// Redirect URI registrada en MyAnimeList.
pub const MAL_REDIRECT_SETTING: &str = "mal_redirect_uri";

/// Redirect URI que la app escucha por defecto para AniList.
pub const ANILIST_DEFAULT_REDIRECT: &str = "http://127.0.0.1:1421/auth/anilist/callback";

/// Redirect URI que la app escucha por defecto para MyAnimeList.
pub const MAL_DEFAULT_REDIRECT: &str = "http://127.0.0.1:1422/auth/mal/callback";

/// Errores al validar o guardar credenciales.
#[derive(Debug, Error)]
pub enum CredentialsError {
    /// El proveedor indicado no existe.
    #[error("proveedor de tracking desconocido: {0}")]
    UnknownProvider(String),
    /// Falta el Client ID.
    #[error("el Client ID es obligatorio")]
    MissingClientId,
    /// Falta el Client Secret.
    #[error("el Client Secret es obligatorio")]
    MissingClientSecret,
    /// La redirect URI no es una URL http(s) válida.
    #[error("la redirect URI no es válida: {0}")]
    InvalidRedirect(String),
    /// Fallo al leer o escribir en SQLite.
    #[error("error de base de datos: {0}")]
    Database(#[from] crate::db::DbError),
}

/// Credenciales completas listas para el flujo OAuth.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderCredentials {
    /// Client ID registrado en el proveedor.
    pub client_id: String,
    /// Client Secret registrado en el proveedor.
    pub client_secret: String,
    /// Redirect URI que debe coincidir con la registrada.
    pub redirect_uri: String,
}

/// Datos que la interfaz puede mostrar de las credenciales.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialView {
    /// Identificador del proveedor (`anilist` o `mal`).
    pub provider: String,
    /// Client ID efectivo (guardado o de `.env`).
    pub client_id: String,
    /// Redirect URI efectiva.
    pub redirect_uri: String,
    /// Indica si hay un secreto guardado o en `.env`.
    pub has_secret: bool,
    /// Indica si el proveedor puede iniciar sesión.
    pub configured: bool,
}

/// Credenciales enviadas desde la interfaz.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialInput {
    /// Client ID.
    pub client_id: String,
    /// Client Secret; vacío conserva el ya guardado.
    #[serde(default)]
    pub client_secret: String,
    /// Redirect URI; vacía usa la predeterminada.
    #[serde(default)]
    pub redirect_uri: String,
}

struct ProviderKeys {
    client_id: &'static str,
    client_secret: &'static str,
    redirect: &'static str,
    client_id_env: &'static str,
    client_secret_env: &'static str,
    redirect_env: &'static str,
    default_redirect: &'static str,
}

fn keys(provider: &str) -> Option<ProviderKeys> {
    match provider {
        "anilist" => Some(ProviderKeys {
            client_id: ANILIST_CLIENT_ID_SETTING,
            client_secret: ANILIST_CLIENT_SECRET_SETTING,
            redirect: ANILIST_REDIRECT_SETTING,
            client_id_env: "ANILIST_CLIENT_ID",
            client_secret_env: "ANILIST_CLIENT_SECRET",
            redirect_env: "ANILIST_REDIRECT_URI",
            default_redirect: ANILIST_DEFAULT_REDIRECT,
        }),
        "mal" => Some(ProviderKeys {
            client_id: MAL_CLIENT_ID_SETTING,
            client_secret: MAL_CLIENT_SECRET_SETTING,
            redirect: MAL_REDIRECT_SETTING,
            client_id_env: "MAL_CLIENT_ID",
            client_secret_env: "MAL_CLIENT_SECRET",
            redirect_env: "MAL_REDIRECT_URI",
            default_redirect: MAL_DEFAULT_REDIRECT,
        }),
        _ => None,
    }
}

fn env_value(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn setting_or_env(database: &Database, key: &str, env: &str) -> DbResult<Option<String>> {
    let stored = database
        .get_setting(key)?
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());

    Ok(stored.or_else(|| env_value(env)))
}

/// Credenciales efectivas, o `None` si falta el Client ID o el secreto.
pub fn effective(database: &Database, provider: &str) -> DbResult<Option<ProviderCredentials>> {
    let keys = keys(provider)
        .ok_or_else(|| crate::db::DbError::InvalidInput("proveedor desconocido".into()))?;
    let view = build_view(database, provider, &keys)?;

    if !view.configured {
        return Ok(None);
    }

    let client_secret = setting_or_env(database, keys.client_secret, keys.client_secret_env)?
        .ok_or_else(|| crate::db::DbError::InvalidInput("falta el client secret".into()))?;

    Ok(Some(ProviderCredentials {
        client_id: view.client_id,
        client_secret,
        redirect_uri: view.redirect_uri,
    }))
}

/// Vista segura de las credenciales, sin el secreto.
pub fn view(database: &Database, provider: &str) -> DbResult<CredentialView> {
    let keys = keys(provider)
        .ok_or_else(|| crate::db::DbError::InvalidInput("proveedor desconocido".into()))?;

    build_view(database, provider, &keys)
}

fn build_view(
    database: &Database,
    provider: &str,
    keys: &ProviderKeys,
) -> DbResult<CredentialView> {
    let client_id =
        setting_or_env(database, keys.client_id, keys.client_id_env)?.unwrap_or_default();
    let client_secret = setting_or_env(database, keys.client_secret, keys.client_secret_env)?;
    let redirect_uri = setting_or_env(database, keys.redirect, keys.redirect_env)?
        .unwrap_or_else(|| keys.default_redirect.to_string());

    Ok(CredentialView {
        provider: provider.to_string(),
        configured: !client_id.is_empty() && client_secret.is_some(),
        client_id,
        has_secret: client_secret.is_some(),
        redirect_uri,
    })
}

/// Valida y guarda las credenciales; un secreto vacío conserva el actual.
pub fn save(
    database: &Database,
    provider: &str,
    input: CredentialInput,
) -> Result<CredentialView, CredentialsError> {
    let keys = keys(provider).ok_or_else(|| CredentialsError::UnknownProvider(provider.into()))?;
    let client_id = input.client_id.trim();

    if client_id.is_empty() {
        return Err(CredentialsError::MissingClientId);
    }

    let redirect_uri = input.redirect_uri.trim();
    let redirect_uri = if redirect_uri.is_empty() {
        keys.default_redirect
    } else {
        redirect_uri
    };

    let parsed = Url::parse(redirect_uri)
        .map_err(|error| CredentialsError::InvalidRedirect(error.to_string()))?;

    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(CredentialsError::InvalidRedirect(
            "debe empezar por http:// o https://".to_string(),
        ));
    }

    let client_secret = input.client_secret.trim();
    let secret = if client_secret.is_empty() {
        setting_or_env(database, keys.client_secret, keys.client_secret_env)?
    } else {
        Some(client_secret.to_string())
    };

    if secret.is_none() {
        return Err(CredentialsError::MissingClientSecret);
    }

    database.set_setting(keys.client_id, client_id)?;
    database.set_setting(keys.redirect, redirect_uri)?;

    if !client_secret.is_empty() {
        database.set_setting(keys.client_secret, client_secret)?;
    }

    view(database, provider).map_err(CredentialsError::from)
}

/// Indica si una clave de ajustes contiene un secreto que no debe copiarse.
pub fn is_secret_setting(key: &str) -> bool {
    matches!(
        key,
        ANILIST_CLIENT_SECRET_SETTING | MAL_CLIENT_SECRET_SETTING
    )
}
