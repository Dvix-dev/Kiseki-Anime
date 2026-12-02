//! Cliente HTTP que ejecuta el contrato de una extensión instalada.
//!
//! Cada llamada es un `POST` a la `baseUrl` del manifiesto con el cuerpo
//! `{ "method": "...", "params": ... }`. La extensión responde con
//! `{ "result": ... }` o `{ "error": "..." }`; el formato está documentado en
//! `docs/extensions.md`.

use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::db::{Database, InstalledExtension};

use super::{
    validate_manifest, AnimeInfo, AnimeRequest, EpisodeSummary, ExtensionError, ExtensionManifest,
    SearchQuery, SearchResultItem, SourceExtension, StreamRequest, StreamSource,
};

/// Tiempo máximo de espera de una llamada a una extensión.
const CALL_TIMEOUT: Duration = Duration::from_secs(20);

/// Extensión instalada que resuelve el contrato por HTTP.
#[derive(Debug, Clone)]
pub struct HttpExtension {
    manifest: ExtensionManifest,
    http: reqwest::blocking::Client,
}

#[derive(Serialize)]
struct ExtensionCall<'a, P: Serialize> {
    method: &'a str,
    params: P,
}

#[derive(Deserialize)]
struct ExtensionReply {
    #[serde(default)]
    result: Option<serde_json::Value>,
    #[serde(default)]
    error: Option<String>,
}

impl HttpExtension {
    /// Prepara la extensión validando su manifiesto.
    pub fn new(manifest: ExtensionManifest) -> Result<Self, ExtensionError> {
        validate_manifest(&manifest)?;

        let http = reqwest::blocking::Client::builder()
            .timeout(CALL_TIMEOUT)
            .build()
            .unwrap_or_default();

        Ok(Self { manifest, http })
    }

    /// Reconstruye la extensión desde el manifiesto guardado al instalarla.
    pub fn from_installed(extension: &InstalledExtension) -> Result<Self, ExtensionError> {
        let manifest_json = extension.manifest_json.as_deref().ok_or_else(|| {
            ExtensionError::Failed(format!(
                "la extensión \"{}\" no tiene un manifiesto guardado",
                extension.id
            ))
        })?;

        let manifest: ExtensionManifest = serde_json::from_str(manifest_json).map_err(|error| {
            ExtensionError::Failed(format!("el manifiesto guardado no es válido: {error}"))
        })?;

        Self::new(manifest)
    }

    fn call<T, P>(&self, method: &str, params: P) -> Result<T, ExtensionError>
    where
        T: DeserializeOwned,
        P: Serialize,
    {
        let response = self
            .http
            .post(&self.manifest.base_url)
            .json(&ExtensionCall { method, params })
            .send()
            .map_err(|error| {
                ExtensionError::Failed(format!("no se pudo contactar con la extensión: {error}"))
            })?;

        let status = response.status();
        let body = response.text().map_err(|error| {
            ExtensionError::Failed(format!("no se pudo leer la respuesta: {error}"))
        })?;

        if !status.is_success() {
            return Err(ExtensionError::Failed(format!(
                "la extensión respondió con estado {status}: {body}"
            )));
        }

        let reply: ExtensionReply = serde_json::from_str(&body).map_err(|error| {
            ExtensionError::Failed(format!("la respuesta no respeta el contrato: {error}"))
        })?;

        if let Some(error) = reply.error {
            return Err(ExtensionError::Failed(error));
        }

        let value = reply.result.ok_or_else(|| {
            ExtensionError::Failed("la extensión no devolvió ningún resultado".to_string())
        })?;

        serde_json::from_value(value).map_err(|error| {
            ExtensionError::Failed(format!("el resultado no respeta el contrato: {error}"))
        })
    }
}

/// Reconstruye una extensión instalada y activa desde la base de datos.
pub fn installed_extension(database: &Database, id: &str) -> Result<HttpExtension, ExtensionError> {
    let installed = database
        .list_extensions()
        .map_err(|error| ExtensionError::Failed(error.to_string()))?
        .into_iter()
        .find(|extension| extension.id == id)
        .ok_or_else(|| {
            ExtensionError::Failed(format!("la extensión \"{id}\" no está instalada"))
        })?;

    if !installed.enabled {
        return Err(ExtensionError::Failed(format!(
            "la extensión \"{id}\" está desactivada"
        )));
    }

    HttpExtension::from_installed(&installed)
}

impl SourceExtension for HttpExtension {
    fn manifest(&self) -> &ExtensionManifest {
        &self.manifest
    }

    fn search(&self, query: &SearchQuery) -> Result<Vec<SearchResultItem>, ExtensionError> {
        self.call("search", query)
    }

    fn anime_info(&self, request: &AnimeRequest) -> Result<AnimeInfo, ExtensionError> {
        self.call("getAnimeInfo", request)
    }

    fn episodes(&self, request: &AnimeRequest) -> Result<Vec<EpisodeSummary>, ExtensionError> {
        self.call("getEpisodes", request)
    }

    fn stream_sources(&self, request: &StreamRequest) -> Result<Vec<StreamSource>, ExtensionError> {
        self.call("getStreamSources", request)
    }
}
